use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Until end of turn": it loses both abilities until then.
fn become_a_copy_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied, Duration::EndOfTurn)
}

/// "Except it has this ability" (CR 707.9a), for good (CR 611.2a): the copy keeps this one ability and not the first.
fn become_a_copy_with_this_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::this_becomes_a_copy_of_target(g, item, |copied| copied.with_ability(item.ability), Duration::Indefinite)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}"), become_a_copy_until_end_of_turn, "{3}: This artifact becomes a copy of target artifact until end of turn.").targets(&[targets::ARTIFACT]),
        ability(cost("{1}{U}{R}"), become_a_copy_with_this_ability, "{1}{U}{R}: This artifact becomes a copy of target artifact, except it has this ability.")
            .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::MIZZIUM_TRANSRELIQUAT
};
