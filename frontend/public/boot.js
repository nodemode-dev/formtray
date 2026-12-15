(function () {
  var root = document.documentElement;
  var android = window.__FORM_PLATFORM__;
  var given = window.__FORMTRAY_CHROME__;
  var chrome = "none";
  if (android && android.os === "android") chrome = "android";
  else if (given && given.os === "macos") chrome = "mac";
  else if (given && given.own) chrome = "own";
  else if (given && given.desktop) chrome = "desktop";
  root.setAttribute("data-chrome", chrome);
  if (android && android.form) root.setAttribute("data-form", android.form);
})();
