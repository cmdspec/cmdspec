// The sidebar is a drawer on a narrow screen and a column on a wide one.
// The two are separate states: a desktop that folded its sidebar must not
// hide the drawer on a phone.

const toggle = document.querySelector(".navtoggle");
const sidebar = document.querySelector(".sidebar");

function wide() {
  return window.matchMedia("(min-width: 901px)").matches;
}

if (toggle && sidebar) {
  const key = "cmdspec.nav-off";

  if (wide() && localStorage.getItem(key) === "1") {
    document.body.classList.add("nav-off");
  }

  toggle.addEventListener("click", () => {
    if (wide()) {
      const off = document.body.classList.toggle("nav-off");
      localStorage.setItem(key, off ? "1" : "0");
      toggle.setAttribute("aria-expanded", String(!off));
    } else {
      const hidden = sidebar.hasAttribute("hidden");
      if (hidden) {
        sidebar.removeAttribute("hidden");
      } else {
        sidebar.setAttribute("hidden", "");
      }
      toggle.setAttribute("aria-expanded", String(hidden));
    }
  });

  if (!wide()) {
    sidebar.setAttribute("hidden", "");
    toggle.setAttribute("aria-expanded", "false");
  }
}
