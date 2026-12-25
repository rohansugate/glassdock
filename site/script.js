(function () {
  "use strict";

  // Mobile nav
  var navToggle = document.getElementById("navToggle");
  var navLinks = document.getElementById("navLinks");
  if (navToggle && navLinks) {
    navToggle.addEventListener("click", function () {
      var open = navLinks.classList.toggle("open");
      navToggle.setAttribute("aria-expanded", open ? "true" : "false");
    });
    navLinks.addEventListener("click", function (e) {
      if (e.target.tagName === "A") {
        navLinks.classList.remove("open");
        navToggle.setAttribute("aria-expanded", "false");
      }
    });
  }

  // Hero clock
  var clock = document.getElementById("heroClock");
  function tick() {
    if (!clock) return;
    var now = new Date();
    var h = now.getHours().toString().padStart(2, "0");
    var m = now.getMinutes().toString().padStart(2, "0");
    clock.textContent = h + ":" + m;
  }
  tick();
  setInterval(tick, 15000);

  // Dock demo
  var stage = document.getElementById("demoStage");
  var note = document.getElementById("demoNote");
  var styleName = "Liquid Glass";
  var positionName = "Bottom";
  var profileName = "Standard";
  var onlyApps = false;

  var profiles = {
    standard: { style: "liquid", position: "bottom", onlyApps: false },
    creator: { style: "porcelain", position: "bottom", onlyApps: false },
    gaming: { style: "black", position: "bottom", onlyApps: false },
    developer: { style: "midnight", position: "left", onlyApps: false },
    zen: { style: "ios", position: "right", onlyApps: true }
  };

  var styles = {
    liquid: "Liquid Glass",
    black: "Black",
    midnight: "Midnight Glass",
    porcelain: "Porcelain White",
    ios: "iOS Glass",
    ember: "Ember",
    ocean: "Ocean",
    none: "No Background"
  };

  function setActive(container, value) {
    if (!container) return;
    var chips = container.querySelectorAll(".chip");
    for (var i = 0; i < chips.length; i++) {
      chips[i].classList.toggle("active", chips[i].dataset.value === value);
    }
  }

  function capitalize(s) {
    return s.charAt(0).toUpperCase() + s.slice(1);
  }

  function updateStage() {
    if (!stage) return;
    stage.classList.toggle("only-apps", onlyApps);
    if (note) {
      note.textContent =
        styleName + " · " + positionName + " · " + profileName + " profile" +
        (onlyApps ? " · Only Apps pill" : "");
    }
  }

  function bindChips(id, onPick) {
    var container = document.getElementById(id);
    if (!container) return null;
    container.addEventListener("click", function (e) {
      var chip = e.target.closest(".chip");
      if (!chip) return;
      onPick(chip.dataset.value);
    });
    return container;
  }

  function markCustom() {
    onlyApps = false;
    profileName = "Custom";
    setActive(profileChips, "");
  }

  var styleChips = bindChips("styleChips", function (value) {
    stage.dataset.style = value;
    styleName = styles[value] || value;
    markCustom();
    setActive(styleChips, value);
    updateStage();
  });

  var positionChips = bindChips("positionChips", function (value) {
    stage.dataset.position = value;
    positionName = capitalize(value);
    markCustom();
    setActive(positionChips, value);
    updateStage();
  });

  var profileChips = bindChips("profileChips", function (value) {
    profileName = capitalize(value === "zen" ? "minimal zen" : value === "developer" ? "developer & focus" : value === "gaming" ? "gaming HUD" : value);
    var p = profiles[value];
    if (p) {
      stage.dataset.style = p.style;
      stage.dataset.position = p.position;
      styleName = styles[p.style];
      positionName = capitalize(p.position);
      onlyApps = p.onlyApps;
      setActive(styleChips, p.style);
      setActive(positionChips, p.position);
    }
    setActive(profileChips, value);
    updateStage();
  });

  // Notch demo tabs
  var tabsWrap = document.getElementById("notchTabs");
  if (tabsWrap) {
    tabsWrap.addEventListener("click", function (e) {
      var tab = e.target.closest(".notch-tab");
      if (!tab) return;
      var name = tab.dataset.tab;
      tabsWrap.querySelectorAll(".notch-tab").forEach(function (t) {
        t.classList.toggle("active", t === tab);
      });
      document.querySelectorAll(".notch-panel").forEach(function (panel) {
        panel.classList.toggle("active", panel.dataset.panel === name);
      });
    });
  }

  updateStage();
})();
