# Releasing a reloadable WinForms WebView2

This optional source adapter belongs inside a Windows Forms host. It has no access to other applications. Add ReloadableView.cs to a project referencing Microsoft.Web.WebView2. The example assumes the host supplies CreateAndAttachView, LoadReadOnlyContentAsync, IsIdleAndSafeToRebuild and the owning panel. The factory must construct a fresh control and attach it to the panel. The predicate must be synchronous, side-effect free and return false whenever work is pending.

```csharp
// Initialize on the UI thread and keep the owner for this panel's lifetime.
var owner = new MemoryWatchLite.ReloadableView(
    CreateAndAttachView, IsIdleAndSafeToRebuild, TimeSpan.FromMinutes(5));

// On first open or return. Handle errors and cancel any pending hide timer.
var view = owner.Acquire();
view.Visible = true;
if (view.CoreWebView2 == null) {
    await view.EnsureCoreWebView2Async(null);
    await LoadReadOnlyContentAsync(view);
}

// Only when this app has finished using the panel and the page is disposable.
view.Visible = false;
owner.MarkHidden();

// In the host's existing UI-thread idle callback, after the grace period.
if (owner.TryRelease()) {
    // Drop any other host references to the old control.
    view = null;
}

// Only at final host shutdown.
owner.Dispose();
```

Use separate event handlers for the stages above. Never release an editor, call, upload, active download, authentication flow or page with unsaved state. Track these conditions in host code. Wait for initialization and navigation to finish. Update the predicate immediately when new work starts. Do not dispose the same control outside the owner. Recreate content from trusted host state on return. Disposal destroys all in-page state. Shared WebView2 processes may remain alive after one control closes.

For a stateful page consider [TrySuspendAsync](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2.trysuspendasync) instead. It may pause execution without releasing all allocations. This adapter uses [WinForms disposal](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.winforms.webview2.dispose) only for explicitly disposable views.
