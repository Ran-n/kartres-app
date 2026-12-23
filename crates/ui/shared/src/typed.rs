/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 22:15:58.211696
+ Revised: 	2026/12/23 22:15:58.211696
*/

//! What a person types. The page alone holds the text while it is typed and the app only listens: the desktop and the
//! phone hear of a letter a moment later, and writing the text back then would undo the letters typed since.

use dioxus::prelude::*;

/// A text being typed, and how often the app has replaced it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typed {
    text: Signal<String>,
    replaced: Signal<u32>,
}

/// A text to type in a [`TextLine`], which starts as `first` says.
pub fn use_typed(first: impl FnOnce() -> String) -> Typed {
    Typed {
        text: use_signal(first),
        replaced: use_signal(|| 0),
    }
}

impl Typed {
    /// The text so far.
    #[must_use]
    pub fn get(&self) -> String {
        self.text.cloned()
    }

    /// The text so far, without drawing again when it changes.
    #[must_use]
    pub fn peek(&self) -> String {
        self.text.peek().clone()
    }

    /// Puts `text` in the field in place of what was typed.
    pub fn replace(&self, text: String) {
        let Self {
            text: mut held,
            mut replaced,
        } = *self;
        if *held.peek() != text {
            held.set(text);
            replaced += 1;
        }
    }

    fn hear(&self, text: String) {
        let mut held = self.text;
        held.set(text);
    }
}

/// A field for one line of text. `verbatim` keeps the keyboard from correcting it. What isn't named here goes to the
/// `input` as it is.
#[component]
pub fn TextLine(
    typed: Typed,
    on_type: Option<EventHandler<String>>,
    on_enter: Option<EventHandler>,
    on_leave: Option<EventHandler>,
    #[props(default = "text")] kind: &'static str,
    #[props(default = "off")] autocomplete: &'static str,
    #[props(default)] verbatim: bool,
    #[props(default)] readonly: bool,
    maxlength: Option<i64>,
    size: Option<i64>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let first = use_memo(move || {
        typed.replaced.read();
        typed.peek()
    });
    let hear = move |event: FormEvent| {
        typed.hear(event.value());
        if let Some(on_type) = on_type {
            on_type.call(event.value());
        }
    };
    let tell = |to: Option<EventHandler>| move |_: FocusEvent| to.into_iter().for_each(|to| to.call(()));
    rsx! {
        // a replaced text comes in a new field: the page ignores a first value once something was typed
        for replaced in [(typed.replaced)()] {
            input {
                key: "{replaced}",
                r#type: kind,
                autocomplete,
                autocapitalize: verbatim.then_some("none"),
                autocorrect: verbatim.then_some("off"),
                spellcheck: verbatim.then_some("false"),
                readonly,
                maxlength,
                size,
                initial_value: "{first}",
                oninput: hear,
                onfocus: tell(on_enter),
                onblur: tell(on_leave),
                ..attributes.clone()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_text_the_app_changes_counts_as_replaced() {
        fn check() -> Element {
            let typed = use_typed(|| "60".into());
            typed.hear("62,5".into());
            assert_eq!((typed.peek().as_str(), *typed.replaced.peek()), ("62,5", 0));
            typed.replace("62,5".into());
            assert_eq!(*typed.replaced.peek(), 0);
            typed.replace("65".into());
            assert_eq!((typed.peek().as_str(), *typed.replaced.peek()), ("65", 1));
            VNode::empty()
        }
        VirtualDom::new(check).rebuild_in_place();
    }
}
