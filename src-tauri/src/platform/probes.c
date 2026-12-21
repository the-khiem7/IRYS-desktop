#include <CoreGraphics/CoreGraphics.h>
#include <stdbool.h>

double irys_idle_seconds(void) {
    return CGEventSourceSecondsSinceLastEventType(kCGEventSourceStateCombinedSessionState,
                                                  kCGAnyInputEventType);
}

// WindowServer returns visible windows front to back. Ignore the menu bar,
// floating panels and desktop, then compare the first normal window with its
// display in global points (also works with Retina and negative origins).
bool irys_fullscreen(void) {
    CFArrayRef windows = CGWindowListCopyWindowInfo(
        kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
        kCGNullWindowID);
    if (!windows) return false;

    bool fullscreen = false;
    for (CFIndex i = 0; i < CFArrayGetCount(windows); ++i) {
        CFDictionaryRef window = CFArrayGetValueAtIndex(windows, i);
        CFNumberRef layer = CFDictionaryGetValue(window, kCGWindowLayer);
        int level;
        if (!layer || !CFNumberGetValue(layer, kCFNumberIntType, &level) || level != 0)
            continue;

        CFDictionaryRef bounds = CFDictionaryGetValue(window, kCGWindowBounds);
        CGRect rect;
        if (!bounds || !CGRectMakeWithDictionaryRepresentation(bounds, &rect)) break;

        CGDirectDisplayID display;
        uint32_t count = 0;
        CGPoint center = CGPointMake(CGRectGetMidX(rect), CGRectGetMidY(rect));
        if (CGGetDisplaysWithPoint(center, 1, &display, &count) == kCGErrorSuccess && count)
            fullscreen = CGRectContainsRect(rect, CGDisplayBounds(display));
        break;
    }
    CFRelease(windows);
    return fullscreen;
}
