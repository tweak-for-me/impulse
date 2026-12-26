import projected from 'virtual:panel-locales';
import { FluentBundle, FluentResource, type FluentVariable } from '@fluent/bundle';
import { setWords } from '@tweak/ui';
import { type ComputedRef, computed, type InjectionKey, inject, provide, watchEffect } from 'vue';

/** The panel's messages of `locales/<tag>.ftl`, by tag. */
const SOURCES = new Map(Object.entries(projected));

function bundle(tag: string, source = SOURCES.get(tag) ?? ''): FluentBundle {
    const made = new FluentBundle(tag, { useIsolating: false });
    made.addResource(new FluentResource(source));
    return made;
}

const ENGLISH = bundle('en');

export type T = (id: string, args?: Record<string, FluentVariable>) => string;

/** The app's language: its tag, for numbers, and its captions. */
export type Words = { tag: string; t: T };

/**
 * Captions in `tag`: the user's override `layers` the app sent, then the shipped file, then English. A layer
 * that lacks a message or cannot format it falls to the next; English answers whatever it can.
 */
export function texts(tag: string, layers: readonly string[] = []): Words {
    const shipped = SOURCES.has(tag) && tag !== 'en' ? [bundle(tag)] : [];
    const stack = [...layers.map((source) => bundle(tag, source)), ...shipped];
    const t: T = (id, args) => {
        for (const source of stack) {
            const message = source.getMessage(id);
            if (!message?.value) continue;
            const errors: Error[] = [];
            const text = source.formatPattern(message.value, args, errors);
            if (errors.length === 0) return text;
        }
        const message = ENGLISH.getMessage(id);
        return message?.value ? ENGLISH.formatPattern(message.value, args) : id;
    };
    return { tag, t };
}

const WORDS: InjectionKey<ComputedRef<Words>> = Symbol('words');
const english = computed(() => texts('en'));

/** The words of everything under the caller, the kit's own too; they follow `words` as the app's language changes. */
export function provideTexts(words: ComputedRef<Words>): void {
    provide(WORDS, words);
    watchEffect(() => {
        const { t } = words.value;
        setWords({
            close: t('panel-drawer-close'),
            off: t('panel-off'),
            on: t('panel-on'),
            clear: t('panel-search-clear'),
        });
    });
}

/** Captions in the app's language: a render that calls it follows a language change. */
export function useT(): T {
    const words = inject(WORDS, english);
    return (id, args) => words.value.t(id, args);
}

/** The app's language tag, for numbers and clocks. */
export function useLanguage(): ComputedRef<string> {
    const words = inject(WORDS, english);
    return computed(() => words.value.tag);
}

/** A cheat's value is shown with all its digits, never rounded. */
export const EXACT: Intl.NumberFormatOptions = { maximumFractionDigits: 20 };

/** Writes a cheat's value as the app's language does. */
export function useExact(): (value: number) => string {
    const tag = useLanguage();
    const format = computed(() => new Intl.NumberFormat(tag.value, EXACT));
    return (value) => format.value.format(value);
}
