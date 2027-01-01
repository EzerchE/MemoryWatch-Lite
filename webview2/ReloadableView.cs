// Add to a WinForms host that references Microsoft.Web.WebView2.
// The host owns all lifecycle calls and must use the UI thread.
using System;
using System.Diagnostics;
using System.Threading;
using Microsoft.Web.WebView2.WinForms;

namespace MemoryWatchLite {
    public sealed class ReloadableView : IDisposable {
        readonly int thread = Thread.CurrentThread.ManagedThreadId;
        readonly Func<WebView2> factory;
        readonly Func<WebView2,bool> canRelease;
        readonly TimeSpan grace;
        readonly Stopwatch hidden = new Stopwatch();
        WebView2 current;
        bool disposed;
        public ReloadableView(Func<WebView2> create, Func<WebView2,bool> safeToRebuild, TimeSpan idle) {
            if (create == null || safeToRebuild == null || idle <= TimeSpan.Zero)
                throw new ArgumentException("Provide a factory, safety check and positive grace period.");
            factory = create;
            canRelease = safeToRebuild;
            grace = idle;
        }
        void CheckThread() {
            if (thread != Thread.CurrentThread.ManagedThreadId) throw new InvalidOperationException("UI thread required.");
            if (disposed) throw new ObjectDisposedException("ReloadableView");
        }
        void VisibilityChanged(object sender, EventArgs args) {
            if (current.Visible) hidden.Reset();
        }
        public WebView2 Acquire() {
            CheckThread();
            hidden.Reset();
            if (current == null) {
                current = factory();
                if (current == null) throw new InvalidOperationException("Missing WebView2.");
                current.VisibleChanged += VisibilityChanged;
            }
            return current;
        }
        // Explicitly opt in only after navigation, uploads and other work finish.
        public void MarkHidden() {
            CheckThread();
            if (current == null || current.Visible) throw new InvalidOperationException("Hide the view first.");
            hidden.Restart();
        }
        public bool TryRelease() {
            CheckThread();
            var view = current;
            if (view == null || view.IsDisposed || view.Visible || !hidden.IsRunning ||
                hidden.Elapsed < grace || view.CoreWebView2 == null ||
                view.CoreWebView2.IsDocumentPlayingAudio || !canRelease(view)) return false;
            if (current != view || view.Visible || !hidden.IsRunning || hidden.Elapsed < grace) return false;
            Drop();
            return true;
        }
        void Drop() {
            hidden.Reset();
            if (current == null) return;
            current.VisibleChanged -= VisibilityChanged;
            current.Dispose();
            current = null;
        }
        public void Dispose() {
            if (disposed) return;
            CheckThread();
            disposed = true;
            Drop();
        }
    }
}
