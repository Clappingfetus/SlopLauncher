/** Big picture's sound, synthesised here so the app ships no audio files: a slow
 * four-chord pad with occasional soft bells, and a swell for the opening. */
const CHORDS = [
  [146.83, 220, 277.18, 329.63], // Dmaj9
  [123.47, 185, 246.94, 293.66], // Bm7
  [98, 196, 246.94, 369.99], // Gmaj7
  [110, 220, 277.18, 329.63], // A
];
const BELLS = [587.33, 659.25, 739.99, 880, 987.77, 1174.66];
const LEVEL = 0.09;
const BAR = 9;

export function createAmbience() {
  if (typeof AudioContext === "undefined") return undefined;
  const context = new AudioContext();
  const master = context.createGain();
  master.gain.value = 0;
  master.connect(context.destination);
  const filter = context.createBiquadFilter();
  filter.type = "lowpass";
  filter.frequency.value = 1100;
  filter.connect(master);
  const echo = context.createDelay(2);
  echo.delayTime.value = 0.62;
  const feedback = context.createGain();
  feedback.gain.value = 0.38;
  echo.connect(feedback).connect(echo);
  echo.connect(master);

  let timer: ReturnType<typeof setInterval> | undefined;
  let next = 0;
  let bar = 0;
  let playing = false;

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
      const chord = CHORDS[bar++ % CHORDS.length];
      for (const note of chord) {
        tone(note * 0.999, next, 3, BAR + 3, 0.11, "sine", filter);
        tone(note * 1.002, next, 3.5, BAR + 2, 0.04, "triangle", filter);
      }
      for (let i = 0; i < 3; i++)
        if (Math.random() < 0.6)
          tone(BELLS[Math.floor(Math.random() * BELLS.length)], next + 1 + i * 2.6 + Math.random(), 0.02, 2.4, 0.05, "sine", echo);
      next += BAR;
    }
  }
  return {
    start() {
      if (playing) return;
      playing = true;
      void context.resume();
      next = context.currentTime + 0.05;
      master.gain.cancelScheduledValues(context.currentTime);
      master.gain.setTargetAtTime(LEVEL, context.currentTime, 1.2);
      schedule();
      timer = setInterval(schedule, 500);
    },
    stop() {
      if (!playing) return;
      playing = false;
      clearInterval(timer);
      master.gain.cancelScheduledValues(context.currentTime);
      master.gain.setTargetAtTime(0, context.currentTime, 0.25);
    },
    /** A rising swell that lands on a chime as the logo appears. */
    intro() {
      void context.resume();
      const now = context.currentTime + 0.05;
      const out = context.createGain();
      out.gain.value = LEVEL * 1.6;
      out.connect(context.destination);
      const sweep = context.createOscillator();
      const gain = context.createGain();
      sweep.type = "triangle";
      sweep.frequency.setValueAtTime(55, now);
      sweep.frequency.exponentialRampToValueAtTime(220, now + 1.5);
      gain.gain.setValueAtTime(0, now);
      gain.gain.linearRampToValueAtTime(0.6, now + 1.4);
      gain.gain.exponentialRampToValueAtTime(0.0001, now + 2.2);
      sweep.connect(gain).connect(out);
      sweep.start(now);
      sweep.stop(now + 2.3);
      [293.66, 440, 554.37, 880, 1174.66].forEach((note, i) =>
        tone(note, now + 1.45 + i * 0.06, 0.02, 2.8, 0.22, "sine", out),
      );
    },
    close() {
      this.stop();
      // Let the fade finish before releasing the device.
      setTimeout(() => void context.close(), 1200);
    },
  };
}
