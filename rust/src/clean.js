(function () {
  if (window.__ytl) return;
  window.__ytl = true;
  var keys = ['adPlacements', 'playerAds', 'adSlots'];
  function clean(o) {
    if (o && typeof o === 'object') {
      keys.forEach(function (k) { delete o[k]; if (o.playerResponse) delete o.playerResponse[k]; });
    }
    return o;
  }
  var parse = JSON.parse;
  JSON.parse = function () { return clean(parse.apply(this, arguments)); };
  if (window.Response) {
    var json = Response.prototype.json;
    Response.prototype.json = function () { return json.call(this).then(clean); };
  }
  clean(window.ytInitialPlayerResponse);
  var css = 'ytm-promoted-sparkles-web-renderer,ytm-promoted-video-renderer,ytm-companion-ad-renderer,' +
    'ytm-companion-slot,ad-slot-renderer,ytm-ad-slot-renderer,.ytp-ad-overlay-container{display:none!important}';
  var muted = false;
  setInterval(function () {
    if (document.head && !document.getElementById('ytl-css')) {
      var s = document.createElement('style');
      s.id = 'ytl-css';
      s.textContent = css;
      document.head.appendChild(s);
    }
    var v = document.querySelector('video');
    var ad = document.querySelector('.ad-showing');
    if (v && ad) {
      if (!v.muted) { v.muted = true; muted = true; }
      if (isFinite(v.duration)) v.currentTime = v.duration;
      var b = document.querySelector('.ytp-ad-skip-button,.ytp-skip-ad-button,.ytp-ad-skip-button-modern');
      if (b) b.click();
    } else if (v && muted) {
      v.muted = false;
      muted = false;
    }
  }, 300);
})();
