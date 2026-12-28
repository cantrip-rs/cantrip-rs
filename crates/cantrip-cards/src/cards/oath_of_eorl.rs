use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens};
use cantrip_oracle as oracle;

/// "III \u{2014} Put an indestructible counter on up to one target Human. You become the monarch." The counter goes on the
/// target while it is still legal (CR 608.2b). With no target chosen the chapter still makes you the monarch (the ruling); a
/// chosen target that has become illegal makes the whole chapter do nothing, so no monarch, and the engine's fizzle stops it
/// before this function runs.
fn put_indestructible_counter_on_target_human_then_become_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(human) = targets::object(g, item, 0) {
        g.add_counters(human, CounterKind::Indestructible, 1);
    }
    effects::become_monarch(g, item)
}

/// "II \u{2014} Create two 2/2 red Human Knight creature tokens with trample and haste." (CR 111.1): both at once.
fn create_two_human_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_KNIGHT, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tokens::create_human_soldiers::<2>, "I \u{2014} Create two 1/1 white Human Soldier creature tokens."),
        chapter(2, create_two_human_knights, "II \u{2014} Create two 2/2 red Human Knight creature tokens with trample and haste."),
        chapter(3, put_indestructible_counter_on_target_human_then_become_monarch, "III \u{2014} Put an indestructible counter on up to one target Human. You become the monarch.")
            .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Human) }>).between(0, 1)]),
    ],
    ..oracle::OATH_OF_EORL
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER, &tokens::HUMAN_KNIGHT];
