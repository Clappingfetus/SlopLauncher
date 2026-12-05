/** Big picture's sound, synthesised here so the app ships no audio files: a slow
 * four-chord pad with soft bells, ticks for the menus and a swell for the opening. */
const CHORDS = [
  [146.83, 220, 277.18, 329.63], // Dmaj9
  [123.47, 185, 246.94, 293.66], // Bm7
  [196, 246.94, 293.66, 369.99], // Gmaj7
  [220, 277.18, 329.63, 440], // A
];
const BELLS = [587.33, 659.25, 739.99, 880, 987.77, 1174.66];
/** Master gain for volume off, low, medium and high. */
const LEVELS = [0, 0.24, 0.55, 0.95];
const BAR = 8;

export function createAmbience() {
  if (typeof AudioContext === "undefined") return undefined;
  const context = new AudioContext();
  // Keeps several overlapping voices from ever clipping.
  const limiter = context.createDynamicsCompressor();
  limiter.threshold.value = -10;
  limiter.connect(context.destination);
  const master = context.createGain();
  master.gain.value = 0;
  master.connect(limiter);
  const effects = context.createGain();
  effects.connect(limiter);
  const filter = context.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.value = 1800;
  filter.connect(master);
  const echo = context.createDelay(2);
  echo.delayTime.value = 0.5;
  const feedback = context.createGain();
  feedback.gain.value = 0.4;
  echo.connect(feedback).connect(echo);
  echo.connect(master);

  let timer: ReturnType<typeof setInterval> | undefined;
  let next = 0;
  let bar = 0;
  let level = LEVELS[2];
  let playing = false;

  const wake = () => {
    if (context.state === "suspended") void context.resume().catch(() => {});
  };
  function tone(frequency: number, start: number, attack: number, length: number, peak: number, type: OscillatorType, out: AudioNode) {
    const oscillator = context.createOscillator();
    const gain = context.createGain();
    oscillator.type = type;
    oscillator.frequency.value = frequency;
    gain.gain.setValueAtTime(0, start);
    gain.gain.linearRampToValueAtTime(peak, start + attack);
    gain.gain.exponentialRampToValueAtTime(0.0001, start + length);
    oscillator.connect(gain).connect(out);
    oscillator.start(start);
    oscillator.stop(start + length + 0.1);
  }
  function schedule() {
    while (next < context.currentTime + 2) {
      const first = bar === 0;
      const chord = CHORDS[bar++ % CHORDS.length];
      for (const note of chord) {
        tone(note * 0.998, next, first ? 0.8 : 2.4, BAR + 3, 0.12, "sine", filter);
        tone(note * 1.003, next, first ? 1.2 : 3, BAR + 2, 0.07, "triangle", filter);
      }
      tone(chord[0] / 2, next, 1.5, BAR + 1, 0.12, "sine", filter);
      for (let i = 0; i < 4; i++)
        if (Math.random() < 0.65)
          tone(BELLS[Math.floor(Math.random() * BELLS.length)], next + 0.6 + i * 1.8 + Math.random() * 0.5, 0.02, 2.2, 0.09, "sine", echo);
      next += BAR;
    }
  }
  function apply() {
    master.gain.cancelScheduledValues(context.currentTime);
    master.gain.setTargetAtTime(playing ? level : 0, context.currentTime, playing ? 0.5 : 0.2);
    effects.gain.value = level;
  }
  return {
    wake,
    setVolume(step: number) {
      level = LEVELS[step] ?? LEVELS[2];
      apply();
    },
    start() {
      wake();
      if (playing) return;
      playing = true;
      next = context.currentTime + 0.05;
      bar = 0;
      apply();
      schedule();
      timer = setInterval(schedule, 400);
    },
    stop() {
      if (!playing) return;
      playing = false;
      clearInterval(timer);
      apply();
    },
    /** A soft click as the cursor moves, and brighter notes for choosing and leaving. */
    cue(kind: "move" | "select" | "back") {
      wake();
      const now = context.currentTime;
      if (kind === "move") tone(620, now, 0.004, 0.07, 0.12, "sine", effects);
      else if (kind === "select") {
        tone(659.25, now, 0.005, 0.18, 0.18, "sine", effects);
        tone(987.77, now + 0.06, 0.005, 0.3, 0.16, "sine", effects);
      } else tone(392, now, 0.005, 0.18, 0.15, "sine", effects);
    },
    /** A rising swell that lands on a chime as the logo appears. */
    intro() {
      wake();
      const now = context.currentTime + 0.05;
      const sweep = context.createOscillator();
      const gain = context.createGain();
      sweep.type = "triangle";
      sweep.frequency.setValueAtTime(55, now);
      sweep.frequency.exponentialRampToValueAtTime(220, now + 1.5);
      gain.gain.setValueAtTime(0, now);
      gain.gain.linearRampToValueAtTime(0.5, now + 1.4);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + 2.2);
      sweep.connect(gain).connect(effects);
      sweep.start(now);
      sweep.stop(now + 2.3);
      [293.66, 440, 554.37, 880, 1174.66].forEach((note, i) =>
        tone(note, now + 1.45 + i * 0.06, 0.02, 2.8, 0.2, "sine", effects),
      );
    },
    close() {
      this.stop();
      // Let the fade finish before releasing the device.
      setTimeout(() => void context.close(), 900);
    },
  };
}
