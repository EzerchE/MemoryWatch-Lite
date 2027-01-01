using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using Microsoft.Web.WebView2.WinForms;
using MemoryWatchLite;

class ViewProbe {
    [DllImport("kernel32.dll")] static extern bool K32GetProcessMemoryInfo(IntPtr h,[Out] ulong[] data,uint size);
    static Dictionary<int,Process> children = new Dictionary<int,Process>();
    static Form form;
    static int created;
    static void Sample(string when) {
        ulong ws=0,commit=0;
        int live=0;
        foreach(var p in children.Values) {
            if(p.HasExited) continue;
            var m=new ulong[12];
            if(!K32GetProcessMemoryInfo(p.Handle,m,96)) throw new Exception("Unreadable process");
            ws+=m[10];commit+=m[9];live++;
        }
        Console.WriteLine("{0} processes={1} privateWSKiB={2} commitKiB={3}",when,live,ws/1024,commit/1024);
    }
    static WebView2 Create() {
        var v=new WebView2();
        v.CreationProperties=new CoreWebView2CreationProperties { UserDataFolder=System.IO.Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"profile") };
        form.Controls.Add(v);
        v.Visible=false;
        var hwnd=v.Handle;
        created++;
        return v;
    }
    static async Task Load(WebView2 v) {
        await v.EnsureCoreWebView2Async(null);
        var ready=new TaskCompletionSource<bool>();
        v.NavigationCompleted+=(s,e)=>ready.TrySetResult(e.IsSuccess);
        v.NavigateToString("<html><script>window.data=new Uint8Array(33554432);for(let i=0;i<data.length;i+=4096)new DataView(data.buffer).setUint32(i,i+123)</script></html>");
        if (!await ready.Task || await v.ExecuteScriptAsync("window.data.length")!="33554432") throw new Exception("Load failed");
        await Task.Delay(1200);
        foreach(var info in v.CoreWebView2.Environment.GetProcessInfos()) {
            int id=info.ProcessId;
            if(!children.ContainsKey(id)){
                var p=Process.GetProcessById(id);
                var handle=p.Handle;
                children.Add(id,p);
            }
        }
    }
    static async Task Run(bool treatment,bool full) {
        bool safe=false;
        using(var owner=new ReloadableView(Create,v=>safe,TimeSpan.FromSeconds(1))){
            await Load(owner.Acquire());
            owner.MarkHidden();
            if(owner.TryRelease()) throw new Exception("Grace failed");
            await Task.Delay(1400);
            if(owner.TryRelease()) throw new Exception("Veto failed");
            Sample("before");
            safe=true;
            if(treatment && !owner.TryRelease()) throw new Exception("Release failed");
            await Task.Delay(5000);
            Sample("5s");
            if(full){await Task.Delay(55000);Sample("60s");await Task.Delay(240000);Sample("300s");}
            var next=owner.Acquire();
            if(treatment) await Load(next);
            if(created!=(treatment?2:1) || await next.ExecuteScriptAsync("window.data.length")!="33554432") throw new Exception("Rebuild failed");
            Sample("return");
        }
    }
    [STAThread] static void Main(string[] args){
        form=new Form{ShowInTaskbar=false};
        var handle=form.Handle;
        form.BeginInvoke(new Action(async delegate {
            try { await Run(args[0]=="release",args.Length>1); }
            catch(Exception e){Console.Error.WriteLine(e);Environment.ExitCode=1;}
            finally {Application.ExitThread();}
        }));
        Application.Run();
        form.Dispose();
    }
}
