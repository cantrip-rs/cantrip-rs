use cantrip_api::*;
use cantrip_mechanics::{copy, myriad, targets, triggers};
use cantrip_oracle as oracle;

/// The myriad the copy has by its exception (CR 707.9a). Not a card anyone plays: a definition for the exception's ability, and the
/// exile it sets up, to be referred to by.
static MYRIAD_EXCEPTION: CardDef =
    CardDef { name: "Copy exception (myriad)", abilities: &[myriad::TRIGGER], delayed: &[myriad::EXILE], ..CardDef::BLANK };

/// "Muddle becomes a copy of up to one target nonlegendary creature you control until end of turn, except it has myriad" (CR
/// 707.9a, 702.116a): it loses this ability for the turn. With no target it stays as it is.
fn become_a_copy_with_myriad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let myriad = AbilityRef { card: g.card_id(&MYRIAD_EXCEPTION), index: 0 };
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied.with_ability(myriad), Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        become_a_copy_with_myriad,
        "Whenever you cast an instant or sorcery spell, Muddle becomes a copy of up to one target nonlegendary creature you control until end of turn, except it has myriad.",
    )
    .targets(&[targets::NONLEGENDARY_CREATURE_YOU_CONTROL.optional()])],
    ..oracle::MUDDLE_THE_EVER_CHANGING
};

pub static EXTRA: &[&CardDef] = &[&MYRIAD_EXCEPTION];
