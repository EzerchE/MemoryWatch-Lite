'use strict';
// No background worker, host list or recurring timer. One selection per browser session.
const ui = id => document.getElementById(id);
const expired = s => Date.now() < s.at || Date.now() - s.at > 120000;
function checkTab(t, active) {
  if (!t || t.active !== active || t.splitViewId >= 0 || t.pinned || t.audible || t.discarded ||
      t.autoDiscardable !== true || t.incognito || t.status !== 'complete' ||
      t.pendingUrl || t.groupId >= 0 || !/^https?:\/\//.test(t.url || ''))
    throw Error('Use an ungrouped, unpinned, silent web page that has finished loading.');
}
async function inspect(id, previous) {
  const [frame] = await chrome.scripting.executeScript({
    target: {tabId: id},
    func: (token, first) => {
      if ((first && document.visibilityState !== 'visible') ||
          document.designMode === 'on' || document.querySelector(
            'iframe,frame,form,input,textarea,select,[contenteditable],audio,video,object,embed,canvas,[role=textbox]')) return false;
      if (first) {
        globalThis.mwlSelection?.cleanup.abort();
        const cleanup = new AbortController();
        const state = {token, href: location.href, dirty:false,cleanup};
        setTimeout(() => {
          cleanup.abort();
          if (globalThis.mwlSelection === state) delete globalThis.mwlSelection;
        },120000);
        globalThis.mwlSelection = state;
        for (const event of ['input','submit','pagehide','beforeinput','hashchange','popstate'])
          addEventListener(event, () => { state.dirty = true; }, {once:true,capture:true,signal:cleanup.signal});
        return true;
      }
      const state = globalThis.mwlSelection;
      return state && !state.dirty && state.href === location.href && state.token === token;
    },
    args:[previous.token, !previous.documentId]
  });
  if (!frame?.result || !frame.documentId || (previous.documentId && frame.documentId !== previous.documentId))
    throw Error('Page changed or contains interactive content. Leave it loaded.');
  return frame.documentId;
}
async function arm(t) {
  checkTab(t,true);
  const s = {id:t.id, win:t.windowId, host:new URL(t.url).hostname, at:Date.now(), token:crypto.randomUUID()};
  s.documentId = await inspect(t.id,s);
  await chrome.storage.session.set({selection:s});
}
async function unload(s) {
  const {selection} = await chrome.storage.session.get('selection');
  if (!selection || selection.token !== s.token || expired(s)) throw Error('Select the page again.');
  const t = await chrome.tabs.get(s.id);
  checkTab(t,false);
  if (t.windowId !== s.win) throw Error('Page moved.');
  await inspect(s.id,s);
  await chrome.storage.session.remove('selection');
  const finalTab = await chrome.tabs.get(s.id);
  checkTab(finalTab,false);
  if (finalTab.url !== t.url || finalTab.windowId !== s.win || expired(s)) throw Error('Page changed.');
  // Chromium variants may replace the tab and return a new ID.
  const discarded = await chrome.tabs.discard(s.id);
  const result = await chrome.tabs.get(discarded?.id ?? s.id);
  if (result.windowId !== s.win || !result.discarded) throw Error('Browser did not confirm unloading.');
  return result.id;
}
async function render() {
  const api = chrome;
  if (!api.storage?.session || !api.scripting?.executeScript || !api.tabs?.discard)
    throw Error('This browser does not support the required APIs.');
  let {selection:s} = await api.storage.session.get('selection');
  if (s && expired(s)) { await api.storage.session.remove('selection'); s=null; }
  const [t] = await api.tabs.query({active:true,currentWindow:true});
  ui('pick').hidden = !!s;
  ui('cancel').hidden = !s;
  ui('release').hidden = !s;
  if (!s) {
    ui('heading').textContent='Choose one page';
    ui('detail').textContent='Select a reloadable page, switch tabs and reopen this panel within two minutes.';
    checkTab(t,true);
    ui('pick').disabled=false;
    ui('pick').onclick = run(async () => { await arm(t); await render(); });
  } else {
    ui('heading').textContent=s.host;
    ui('detail').textContent=t?.id===s.id ? 'Switch tabs and reopen this panel within two minutes.' : 'Unload the selected tab? Returning to it will reload the page.';
    ui('release').disabled = !t || t.id===s.id || t.windowId!==s.win;
    ui('release').onclick = run(async () => {
      await unload(s);
      ui('release').hidden=ui('cancel').hidden=true;
      ui('detail').textContent='Unloaded. Return to the tab to reload it.';
    });
    ui('cancel').onclick = run(async () => { await api.storage.session.remove('selection'); await render(); });
  }
}
function run(fn) {
  return async () => {
    ui('status').textContent='';
    ui('pick').disabled=ui('release').disabled=true;
    try { await fn(); } catch(e) { ui('status').textContent=e.message; }
  };
}
run(render)();
