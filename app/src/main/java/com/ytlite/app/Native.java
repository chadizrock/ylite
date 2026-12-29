package com.ytlite.app;

final class Native {
    static { System.loadLibrary("ytlite"); }
    static native boolean shouldBlock(String url);
    static native String script();
}
