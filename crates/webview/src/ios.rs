//! The iOS backend: a `WKWebView` over a non-persistent data store, on a sheet over Sonora's
//! window. UIKit and WebKit are main-thread only, and so is every call here; WebKit runs the
//! cookie completion on the main thread too, which is what lets `Fetch` sit in an `Rc`.
//!
//! The WebKit bindings declare `WKWebView` for macOS alone, so the view is held as the `UIView`
//! it is and its own methods are sent by name.

use std::cell::RefCell;
use std::ptr::NonNull;
use std::rc::Rc;

use anyhow::{Context as _, Result};
use block2::{DynBlock, RcBlock};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{MainThreadMarker, MainThreadOnly as _, msg_send};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSError, NSHTTPCookie, NSString, NSURL, NSURLRequest};
use objc2_ui_kit::{UIApplication, UIView, UIViewController, UIWindow, UIWindowScene};
use objc2_web_kit::{
    WKHTTPCookieStore, WKUserScript, WKUserScriptInjectionTime, WKWebViewConfiguration,
    WKWebsiteDataStore,
};

use crate::native::{Fetch, HEIGHT, Reading, WIDTH};
use crate::{Cookie, Target};

/// Mobile Safari's own user agent. WebKit's default leaves out the `Version/… Safari/…` tail,
/// and Google refuses to sign in a browser it reads as embedded.
const USER_AGENT: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.5 Mobile/15E148 Safari/604.1";

/// How see-through a background view is. WebKit stops running a page whose view is hidden or
/// fully transparent, so the view stays in the window, a point wide and all but invisible.
const BACKGROUND_ALPHA: f64 = 0.01;

/// What the completion of `evaluateJavaScript:completionHandler:` is called with.
type Evaluated = DynBlock<dyn Fn(*mut AnyObject, *mut NSError)>;

pub(crate) fn supported() -> bool {
    true
}

pub(crate) struct Window {
    view: Retained<UIView>,
    cookies: Retained<WKHTTPCookieStore>,
    fetch: Rc<RefCell<Fetch>>,
    /// The sheet a shown window stands on. A background window has none: its view sits in
    /// Sonora's own window instead.
    sheet: Option<Retained<UIViewController>>,
    /// Whether `close` has been called. This is what `closed` answers for a background window.
    dismissed: Rc<RefCell<bool>>,
}

impl Window {
    pub(crate) fn open(target: &Target) -> Result<Self> {
        let mtm =
            MainThreadMarker::new().context("the sign-in window has to open on the main thread")?;
        let url = NSURL::URLWithString(&NSString::from_str(&target.url))
            .context("cannot parse the sign-in url")?;
        let window = key_window(mtm).context("there is no window to open the sign-in over")?;
        let frame = match target.shown {
            true => CGRect::new(
                CGPoint::ZERO,
                CGSize::new(f64::from(WIDTH), f64::from(HEIGHT)),
            ),
            false => CGRect::new(CGPoint::ZERO, CGSize::new(1., 1.)),
        };

        // The view copies the configuration, so the store is read back off the view afterwards.
        let configuration = unsafe { WKWebViewConfiguration::new(mtm) };
        let store = unsafe { WKWebsiteDataStore::nonPersistentDataStore(mtm) };
        unsafe { configuration.setWebsiteDataStore(&store) };
        let class = AnyClass::get(c"WKWebView").context("WebKit is not loaded")?;
        // SAFETY: `WKWebView` is a `UIView` on iOS, and this is its designated initializer.
        let view: Retained<UIView> = unsafe {
            let allocated: Allocated<UIView> = msg_send![class, alloc];
            msg_send![allocated, initWithFrame: frame, configuration: &*configuration]
        };
        let agent = NSString::from_str(target.agent.as_deref().unwrap_or(USER_AGENT));
        // SAFETY: the view is a `WKWebView`, which takes its agent as a string.
        let _: () = unsafe { msg_send![&*view, setCustomUserAgent: &*agent] };
        // SAFETY: a `WKWebView` hands out the configuration it copied.
        let kept: Retained<WKWebViewConfiguration> = unsafe { msg_send![&*view, configuration] };
        let styling = crate::styling(target);
        for source in target.script.iter().chain(&styling) {
            // The view copied the configuration, so the script goes into the copy it kept.
            let script = unsafe {
                WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                    WKUserScript::alloc(mtm),
                    &NSString::from_str(source),
                    WKUserScriptInjectionTime::AtDocumentStart,
                    true,
                )
            };
            unsafe { kept.userContentController().addUserScript(&script) };
        }
        let cookies = unsafe { kept.websiteDataStore().httpCookieStore() };

        let sheet = match target.shown {
            true => {
                let sheet = UIViewController::new(mtm);
                sheet.setTitle(Some(&NSString::from_str(&target.title)));
                sheet.setView(Some(&view));
                top_of(&window)
                    .context("the window has nothing to show the sign-in over")?
                    .presentViewController_animated_completion(&sheet, true, None);
                Some(sheet)
            }
            false => {
                view.setAlpha(BACKGROUND_ALPHA);
                view.setUserInteractionEnabled(false);
                window.addSubview(&view);
                None
            }
        };
        let window = Self {
            view,
            cookies,
            fetch: Rc::new(RefCell::new(Fetch::Idle)),
            sheet,
            dismissed: Rc::new(RefCell::new(false)),
        };
        window.request(&url);
        Ok(window)
    }

    /// True once the window is gone. A sheet is gone once nothing presents it, which is also how
    /// a swipe down by the user reads; a background view is gone only when the app closes it.
    pub(crate) fn closed(&self) -> bool {
        match &self.sheet {
            Some(sheet) => sheet.presentingViewController().is_none(),
            None => *self.dismissed.borrow(),
        }
    }

    pub(crate) fn host(&self) -> Option<String> {
        // SAFETY: a `WKWebView` answers `URL` with the page's url or nil.
        let url: Option<Retained<NSURL>> = unsafe { msg_send![&*self.view, URL] };
        url?.host().map(|host| host.to_string())
    }

    /// Hands back a finished cookie fetch, or starts one when none is in flight.
    pub(crate) fn fetch(&mut self) -> Option<Vec<Cookie>> {
        let reading = self.fetch.borrow_mut().take();
        match reading {
            Reading::Done(cookies) => return Some(cookies),
            Reading::Waiting => return None,
            Reading::Start => {}
        }
        let slot = self.fetch.clone();
        let done = RcBlock::new(move |found: NonNull<NSArray<NSHTTPCookie>>| {
            let found = unsafe { found.as_ref() };
            let cookies = found
                .iter()
                .map(|cookie| Cookie {
                    name: cookie.name().to_string(),
                    value: cookie.value().to_string(),
                    domain: cookie.domain().to_string(),
                })
                .collect();
            *slot.borrow_mut() = Fetch::Done(cookies);
        });
        unsafe { self.cookies.getAllCookies(&done) };
        None
    }

    /// Navigates the view to `url`; a url that does not parse is ignored.
    pub(crate) fn load(&self, url: &str) {
        if let Some(url) = NSURL::URLWithString(&NSString::from_str(url)) {
            self.request(&url);
        }
    }

    /// Evaluates `script` in the page world, where the user script runs too.
    pub(crate) fn run(&self, script: &str) {
        let script = NSString::from_str(script);
        // SAFETY: a `WKWebView` takes a script and a completion that may be nil.
        let _: () = unsafe {
            msg_send![
                &*self.view,
                evaluateJavaScript: &*script,
                completionHandler: None::<&Evaluated>
            ]
        };
    }

    pub(crate) fn close(&self) {
        match &self.sheet {
            Some(sheet) => {
                if !self.closed() && !sheet.isBeingDismissed() {
                    sheet.dismissViewControllerAnimated_completion(true, None);
                }
            }
            None => self.view.removeFromSuperview(),
        }
        *self.dismissed.borrow_mut() = true;
    }

    fn request(&self, url: &NSURL) {
        let request = NSURLRequest::requestWithURL(url);
        // SAFETY: a `WKWebView` loads a request and answers with the navigation it started.
        let _: Option<Retained<NSObject>> =
            unsafe { msg_send![&*self.view, loadRequest: &*request] };
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        self.close();
    }
}

/// Sonora's window, which is the key window of the one scene an iPhone app has.
fn key_window(mtm: MainThreadMarker) -> Option<Retained<UIWindow>> {
    UIApplication::sharedApplication(mtm)
        .connectedScenes()
        .iter()
        .find_map(|scene| scene.downcast::<UIWindowScene>().ok()?.keyWindow())
}

/// The view controller nothing is presented over yet, which is the one that may present.
fn top_of(window: &UIWindow) -> Option<Retained<UIViewController>> {
    let mut top = window.rootViewController()?;
    while let Some(presented) = top.presentedViewController() {
        top = presented;
    }
    Some(top)
}
