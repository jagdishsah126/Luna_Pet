chrome.action.onClicked.addListener(async tab => {
  if (!/^https:\/\/(www\.)?instagram\.com\/reels?\//.test(tab.url || "")) return;
  await chrome.scripting.executeScript({ target: {tabId:tab.id}, func: session });
});

function session() {
  if (window.lunaCancel) return window.lunaCancel();
  const badge = document.createElement("button");
  badge.style.cssText = "position:fixed;top:24px;right:24px;z-index:2147483647;padding:12px 18px;border:1px solid pink;border-radius:22px;background:#261e39;color:white;font:15px sans-serif;cursor:pointer";
  document.body.append(badge);
  let left = 3, next = Date.now() + 20000;
  const cancel = () => {
    clearInterval(timer);
    document.removeEventListener("visibilitychange", cancel);
    window.removeEventListener("blur", cancel);
    badge.remove();
    delete window.lunaCancel;
  };
  const tick = () => {
    if (!document.hasFocus() || document.hidden || !/^\/reels?\//.test(location.pathname)) return cancel();
    const seconds = Math.ceil((next-Date.now())/1000);
    badge.textContent = "Luna · " + left + " left · " + Math.max(0,seconds) + "s · Stop";
    if (seconds > 0) return;
    if (Date.now()-next > 1500 || document.querySelector('[role="dialog"],textarea:focus,input:focus,[contenteditable=true]:focus')) return cancel();
    const video = [...document.querySelectorAll("video")].find(v => {
      const r = v.getBoundingClientRect();
      return !v.paused && r.width>0 && r.top < innerHeight/2 && r.bottom > innerHeight/2;
    });
    if (!video) return cancel();
    let box = video.parentElement;
    while (box && !(box.scrollHeight > box.clientHeight+100 && /auto|scroll/.test(getComputedStyle(box).overflowY))) box=box.parentElement;
    if (!box || box===document.body || box===document.documentElement) return cancel();
    box.scrollBy({top:box.clientHeight,behavior:"smooth"});
    if (--left === 0) return cancel();
    next = Date.now()+20000;
  };
  const timer=setInterval(tick,250);
  window.lunaCancel=cancel;
  badge.onclick=cancel;
  window.addEventListener("blur",cancel);
  document.addEventListener("visibilitychange",cancel);
  tick();
}
