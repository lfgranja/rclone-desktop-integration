/* Minimal input injector for the virtual display (no xdotool on the host).
 * Usage: inject key Tab Return ... | inject click X Y | inject move X Y
 * Built against libXtst only; no window is opened. */
#include <X11/Xlib.h>
#include <X11/extensions/XTest.h>
#include <X11/keysym.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

int main(int argc, char **argv) {
    Display *display = XOpenDisplay(NULL);
    if (display == NULL) {
        fprintf(stderr, "inject: no display\n");
        return 1;
    }
    if (argc >= 2 && strcmp(argv[1], "click") == 0 && argc == 4) {
        XTestFakeMotionEvent(display, -1, atoi(argv[2]), atoi(argv[3]), CurrentTime);
        XTestFakeButtonEvent(display, 1, True, CurrentTime);
        XTestFakeButtonEvent(display, 1, False, CurrentTime);
        XFlush(display);
    } else if (argc >= 2 && strcmp(argv[1], "move") == 0 && argc == 4) {
        XTestFakeMotionEvent(display, -1, atoi(argv[2]), atoi(argv[3]), CurrentTime);
        XFlush(display);
    } else {
        for (int i = 1; i < argc; i++) {
            KeySym symbol = XStringToKeysym(argv[i]);
            if (symbol == NoSymbol) {
                fprintf(stderr, "inject: unknown keysym %s\n", argv[i]);
                XCloseDisplay(display);
                return 2;
            }
            KeyCode code = XKeysymToKeycode(display, symbol);
            XTestFakeKeyEvent(display, code, True, CurrentTime);
            XTestFakeKeyEvent(display, code, False, CurrentTime);
            XFlush(display);
            usleep(80000);
        }
    }
    XCloseDisplay(display);
    return 0;
}
