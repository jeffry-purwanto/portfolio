(() => {
  const $ = id => document.getElementById(id);
  const rm = matchMedia("(prefers-reduced-motion:reduce)").matches;
  const io = new IntersectionObserver(es => es.forEach(e => {
    if (e.isIntersecting) { e.target.classList.add(e.target.classList.contains("rv") ? "in" : "on"); io.unobserve(e.target); }
  }), { threshold: .1 });
  document.querySelectorAll(".rv,.st").forEach(e => io.observe(e));

  const bar = $("bar"), links = [...document.querySelectorAll(".links a")];
  const secs = [document.querySelector("header.hero"), ...["about", "skills", "experience", "certs", "contact"].map($)];
  let tk = -1;
  function onScroll() {
    const h = document.documentElement, p = scrollY / ((h.scrollHeight - innerHeight) || 1);
    bar.style.transform = `scaleX(${Math.min(1, Math.max(0, p))})`;
    let a = 0;
    secs.forEach((s, i) => { if (s.getBoundingClientRect().top < innerHeight * .5) a = i; });
    if (a !== tk) {
      tk = a;
      document.body.style.setProperty("--tone", `var(--t${a})`);
      links.forEach(l => l.classList.toggle("on", l.getAttribute("href") === "#" + secs[a].id));
    }
  }
  addEventListener("scroll", () => requestAnimationFrame(onScroll), { passive: true });
  onScroll();

  const lan = $("lan"), c3 = $("c3");
  if (!rm) lan.addEventListener("pointermove", e => {
    if (e.pointerType === "touch") return;
    const r = c3.getBoundingClientRect(), x = (e.clientX - r.left) / r.width - .5, y = (e.clientY - r.top) / r.height - .5;
    c3.classList.add("drag");
    c3.style.setProperty("--rx", (-y * 14) + "deg");
    c3.style.setProperty("--ry", (x * 18) + "deg");
    c3.style.setProperty("--gx", (x + .5) * 100 + "%");
    c3.style.setProperty("--gy", (y + .5) * 100 + "%");
  });
  lan.addEventListener("pointerleave", () => {
    c3.classList.remove("drag");
    c3.style.setProperty("--rx", "0deg");
    c3.style.setProperty("--ry", "0deg");
  });
})();
