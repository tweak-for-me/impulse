type Formats = { two: Intl.NumberFormat; hours: Intl.NumberFormat };

// Made once per language: one costs more than the tick that uses it.
const formats = new Map<string, Formats>();

function formatsOf(tag: string): Formats {
    let found = formats.get(tag);
    if (!found) {
        found = {
            two: new Intl.NumberFormat(tag, { minimumIntegerDigits: 2, useGrouping: false }),
            hours: new Intl.NumberFormat(tag),
        };
        formats.set(tag, found);
    }
    return found;
}

/** The clock while nothing runs. */
export const NO_CLOCK = '--:--:--';

/** Seconds as `mm:ss`, or `h:mm:ss` from the first hour, in the digits of `tag`. */
export function formatClock(tag: string, seconds: number): string {
    const whole = Math.max(0, Math.floor(seconds));
    const { two, hours } = formatsOf(tag);
    const clock = `${two.format(Math.floor(whole / 60) % 60)}:${two.format(whole % 60)}`;
    const hour = Math.floor(whole / 3600);
    return hour > 0 ? `${hours.format(hour)}:${clock}` : clock;
}
