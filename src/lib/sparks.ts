/** The opening's particles: they stream in, snap into a ring, then burst. */
export function sparks(node: HTMLCanvasElement) {
  const context = node.getContext("2d");
  if (!context) return () => {};
  const ratio = Math.min(2, devicePixelRatio || 1);
  const width = (node.width = innerWidth * ratio);
  const height = (node.height = innerHeight * ratio);
  const accent = getComputedStyle(document.documentElement).getPropertyValue("--accent").trim() || "#9cc5ff";
  const ring = Math.min(width, height) * 0.16;
  const dots = Array.from({ length: 640 }, (_, i) => {
    const angle = (i / 640) * Math.PI * 2 + Math.random() * 0.05;
    const far = Math.max(width, height) * (0.6 + Math.random() * 0.5);
    const from = Math.random() * Math.PI * 2;
    return {
      angle,
      x: width / 2 + Math.cos(from) * far,
      y: height / 2 + Math.sin(from) * far,
      delay: Math.random() * 0.45,
      speed: 0.5 + Math.random(),
      size: (0.6 + Math.random() * 1.8) * ratio,
      white: Math.random() < 0.25,
    };
  });
  const started = performance.now();
  let frame = 0;
  const draw = (now: number) => {
    const t = (now - started) / 1000;
    context.globalCompositeOperation = "destination-out";
    context.fillStyle = "rgba(0,0,0,0.28)";
    context.fillRect(0, 0, width, height);
    context.globalCompositeOperation = "lighter";
    for (const dot of dots) {
      const gather = Math.min(1, Math.max(0, (t - dot.delay) / 1.1));
      const ease = 1 - (1 - gather) ** 4;
      const spin = dot.angle + (1 - ease) * 2.4;
      const burst = Math.max(0, t - 1.55);
      const radius = ring * (1 + burst * burst * 7 * dot.speed);
      context.globalAlpha = Math.max(0, gather - burst * 0.75);
      context.fillStyle = dot.white ? "#ffffff" : accent;
      context.beginPath();
      context.arc(
        dot.x + (width / 2 + Math.cos(spin) * radius - dot.x) * ease,
        dot.y + (height / 2 + Math.sin(spin) * radius - dot.y) * ease,
        dot.size,
        0,
        Math.PI * 2,
      );
      context.fill();
    }
    context.globalAlpha = 1;
    if (t < 3.2) frame = requestAnimationFrame(draw);
  };
  frame = requestAnimationFrame(draw);
  return () => cancelAnimationFrame(frame);
}
