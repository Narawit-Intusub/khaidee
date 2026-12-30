let context: AudioContext | undefined;

function tone(frequency: number, start: number, length: number) {
  context ??= new AudioContext();
  const at = context.currentTime + start;
  const oscillator = context.createOscillator();
  const gain = context.createGain();
  oscillator.type = "square";
  oscillator.frequency.value = frequency;
  gain.gain.setValueAtTime(0.06, at);
  gain.gain.exponentialRampToValueAtTime(0.0001, at + length);
  oscillator.connect(gain).connect(context.destination);
  oscillator.start(at);
  oscillator.stop(at + length);
}

/** เสียงสั้นสูง = เข้าบิลแล้ว คนขายไม่ต้องหันมาดูจอ */
export const beepOk = () => play([[1760, 0, 0.09]]);
/** เสียงต่ำสองครั้ง = ไม่เข้าบิล */
export const beepBad = () =>
  play([
    [300, 0, 0.16],
    [300, 0.2, 0.22],
  ]);

function play(notes: [number, number, number][]) {
  try {
    for (const note of notes) tone(...note);
  } catch {
    // เครื่องที่ไม่มีลำโพงต้องขายได้ตามปกติ
  }
}
