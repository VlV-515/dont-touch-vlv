//! The notice in the center of the screen: a native panel that never takes focus.

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;

use block2::RcBlock;
use dtvlv_core::{text, Settings, Text, Theme};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAnimationContext, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSAttributedStringNSStringDrawing, NSBackingStoreType, NSBezierPath, NSColor, NSFont,
    NSFontAttributeName, NSFontWeightBold, NSFontWeightMedium, NSForegroundColorAttributeName,
    NSLineCapStyle, NSLineJoinStyle, NSMutableParagraphStyle, NSPanel,
    NSParagraphStyleAttributeName, NSScreen, NSScreenSaverWindowLevel, NSTextAlignment, NSView,
    NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{
    NSArray, NSAttributedString, NSDictionary, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes,
    NSSize, NSString, NSTimer,
};

const WIDTH: f64 = 290.0;
const HEIGHT: f64 = 204.0;
const FADE_IN: f64 = 0.12;
const FADE_OUT: f64 = 0.22;

/// What the notice draws above its title.
#[derive(Clone, Copy, Debug)]
pub enum Art {
    /// A key with a check mark.
    Unlocked,
    /// A key with an exclamation mark.
    Warning,
}

impl Art {
    /// A reason takes longer to read than a confirmation.
    fn seconds(self) -> f64 {
        match self {
            Self::Unlocked => 0.9,
            Self::Warning => 3.5,
        }
    }
}

/// Ayu colors, the same values as `src/app.css`.
#[derive(Clone, Copy)]
struct Palette {
    panel: u32,
    line: u32,
    ink: u32,
    muted: u32,
    accent: u32,
    accent_edge: u32,
    danger: u32,
    danger_edge: u32,
    on_key: u32,
}

const DARK: Palette = Palette {
    panel: 0x0f131a,
    line: 0x252c38,
    ink: 0xc8c6bf,
    muted: 0x8d95a1,
    accent: 0xe6b450,
    accent_edge: 0xa87a25,
    danger: 0xf26d78,
    danger_edge: 0xa84049,
    on_key: 0x1a1200,
};
const LIGHT: Palette = Palette {
    panel: 0xf3f4f5,
    line: 0xd5d9dd,
    ink: 0x3f454b,
    muted: 0x626a72,
    accent: 0xf2ae49,
    accent_edge: 0xc07f1f,
    danger: 0xe8707f,
    danger_edge: 0xbd3247,
    on_key: 0x2b1b00,
};

fn color(rgb: u32, alpha: f64) -> Retained<NSColor> {
    let part = |shift: u32| f64::from((rgb >> shift) & 0xff) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), alpha)
}

fn rounded(x: f64, y: f64, width: f64, height: f64, radius: f64) -> Retained<NSBezierPath> {
    let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(width, height));
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius)
}

/// Draws centered text, in as many lines as it needs, from `y` down.
fn draw_text(text: &str, size: f64, bold: bool, ink: u32, y: f64) {
    const MARGIN: f64 = 18.0;
    // SAFETY: constants exported by AppKit.
    let (weight, keys) = unsafe {
        let weight = if bold { NSFontWeightBold } else { NSFontWeightMedium };
        let keys =
            [NSFontAttributeName, NSForegroundColorAttributeName, NSParagraphStyleAttributeName];
        (weight, keys)
    };
    let font = NSFont::systemFontOfSize_weight(size, weight);
    let ink = color(ink, 1.0);
    let paragraph = NSMutableParagraphStyle::new();
    paragraph.setAlignment(NSTextAlignment::Center);
    let values: [&AnyObject; 3] = [&font, &ink, &paragraph];
    let attributes = NSDictionary::from_slices(&keys, &values);
    // SAFETY: the values have the types these attributes expect.
    let line = unsafe {
        NSAttributedString::initWithString_attributes(
            NSAttributedString::alloc(),
            &NSString::from_str(text),
            Some(&attributes),
        )
    };
    let origin = NSPoint::new(MARGIN, y);
    line.drawInRect(NSRect::new(origin, NSSize::new(WIDTH - 2.0 * MARGIN, HEIGHT - y)));
}

struct Ivars {
    art: Art,
    title: &'static str,
    detail: &'static str,
    theme: Theme,
}

define_class!(
    // SAFETY: NSView allows subclassing and the class does not implement Drop.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct OverlayView;

    impl OverlayView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            self.draw();
        }
    }
);

impl OverlayView {
    fn new(mtm: MainThreadMarker, ivars: Ivars) -> Retained<Self> {
        let frame = NSRect::new(NSPoint::ZERO, NSSize::new(WIDTH, HEIGHT));
        let this = Self::alloc(mtm).set_ivars(ivars);
        // SAFETY: designated initializer of NSView.
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }

    fn is_dark(&self) -> bool {
        match self.ivars().theme {
            Theme::Dark => true,
            Theme::Light => false,
            Theme::System => {
                // SAFETY: constants exported by AppKit.
                let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
                self.effectiveAppearance()
                    .bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[light, dark]))
                    .is_some_and(|name| *name == *dark)
            }
        }
    }

    fn draw(&self) {
        let palette = if self.is_dark() { DARK } else { LIGHT };
        let card = rounded(0.5, 0.5, WIDTH - 1.0, HEIGHT - 1.0, 20.0);
        color(palette.panel, 0.97).setFill();
        card.fill();
        color(palette.line, 1.0).setStroke();
        card.stroke();

        let ivars = self.ivars();
        draw_key(ivars.art, palette);
        draw_text(ivars.title, 19.0, true, palette.ink, 116.0);
        draw_text(ivars.detail, 12.5, false, palette.muted, 144.0);
    }
}

/// The key of the app icon, with a mark.
fn draw_key(art: Art, palette: Palette) {
    const SIDE: f64 = 68.0;
    const TOP: f64 = 26.0;
    let left = (WIDTH - SIDE) / 2.0;
    let (face, edge) = match art {
        Art::Unlocked => (palette.accent, palette.accent_edge),
        Art::Warning => (palette.danger, palette.danger_edge),
    };
    color(edge, 1.0).setFill();
    rounded(left, TOP + 7.0, SIDE, SIDE, 17.0).fill();
    color(face, 1.0).setFill();
    rounded(left, TOP, SIDE, SIDE, 17.0).fill();

    let mark = NSBezierPath::new();
    let point = |x: f64, y: f64| NSPoint::new(left + x, TOP + y);
    match art {
        Art::Unlocked => {
            mark.moveToPoint(point(20.0, 35.0));
            mark.lineToPoint(point(30.0, 45.0));
            mark.lineToPoint(point(49.0, 24.0));
        }
        Art::Warning => {
            mark.moveToPoint(point(34.0, 18.0));
            mark.lineToPoint(point(34.0, 37.0));
            mark.moveToPoint(point(34.0, 49.0));
            mark.lineToPoint(point(34.0, 49.5));
        }
    }
    mark.setLineWidth(7.0);
    mark.setLineCapStyle(NSLineCapStyle::Round);
    mark.setLineJoinStyle(NSLineJoinStyle::Round);
    color(palette.on_key, 1.0).setStroke();
    mark.stroke();
}

thread_local! {
    static PANEL: RefCell<Option<Retained<NSPanel>>> = const { RefCell::new(None) };
    /// Counts notices, so an old timer cannot close a newer one.
    static CURRENT: Cell<u64> = const { Cell::new(0) };
}

/// Shows a notice on the display with keyboard focus, replacing the previous one.
pub fn show(art: Art, title: Text, detail: Text, settings: &Settings) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let Some(screen) = NSScreen::mainScreen(mtm) else { return };
    let visible = screen.visibleFrame();
    let origin = NSPoint::new(
        visible.origin.x + (visible.size.width - WIDTH) / 2.0,
        visible.origin.y + (visible.size.height - HEIGHT) / 2.0,
    );
    let frame = NSRect::new(origin, NSSize::new(WIDTH, HEIGHT));
    let (title, detail) = (text(settings.language, title), text(settings.language, detail));
    let view = OverlayView::new(mtm, Ivars { art, title, detail, theme: settings.theme });
    let panel = panel(mtm, frame);
    panel.setContentView(Some(&view));

    if let Some(old) = PANEL.replace(Some(panel.clone())) {
        old.close();
    }
    let id = CURRENT.get() + 1;
    CURRENT.set(id);

    panel.orderFrontRegardless();
    fade(&panel, 1.0, FADE_IN, None);
    let block = RcBlock::new(move |_: NonNull<NSTimer>| hide(id));
    // SAFETY: the timer runs on the main run loop, the thread that owns the block.
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(art.seconds(), false, &block);
        NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
    }
}

fn panel(mtm: MainThreadMarker, frame: NSRect) -> Retained<NSPanel> {
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    // SAFETY: `Retained` owns the panel, so AppKit must not release it on close.
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setOpaque(false);
    panel.setHasShadow(false);
    panel.setIgnoresMouseEvents(true);
    panel.setLevel(NSScreenSaverWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    panel.setAlphaValue(0.0);
    panel
}

/// Fades a notice out and closes it, unless a newer one replaced it.
fn hide(id: u64) {
    if CURRENT.get() != id {
        return;
    }
    let close = RcBlock::new(move || {
        if CURRENT.get() == id {
            if let Some(panel) = PANEL.take() {
                panel.close();
            }
        }
    });
    if let Some(panel) = PANEL.with_borrow(Clone::clone) {
        fade(&panel, 0.0, FADE_OUT, Some(&close));
    }
}

fn fade(panel: &NSPanel, alpha: f64, seconds: f64, done: Option<&RcBlock<dyn Fn()>>) {
    let changes = RcBlock::new(|context: NonNull<NSAnimationContext>| {
        // SAFETY: the context is valid during the callback.
        unsafe { context.as_ref() }.setDuration(seconds);
        // SAFETY: `animator` returns a proxy that accepts the messages of the window.
        unsafe {
            let animator: Retained<AnyObject> = msg_send![panel, animator];
            let _: () = msg_send![&*animator, setAlphaValue: alpha];
        }
    });
    NSAnimationContext::runAnimationGroup_completionHandler(&changes, done.map(|block| &**block));
}
