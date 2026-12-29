use cantrip_api::*;
use cantrip_mechanics::{copy, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Uchuulon's power is equal to the number of Crabs, Oozes, and/or Horrors you control" (CR 604.3, layer 7a): each permanent
/// you control with any of the three types, counted once however many it has, the types read through the words of its text
/// (CR 612.2).
fn power_is_crabs_oozes_and_horrors(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let words = q.words(source);
    let types = [Subtype::Crab, Subtype::Ooze, Subtype::Horror].map(|s| words.subtype(s));
    chars.power = Some(lands::count_you_control(q, source, &|c| types.iter().any(|&t| c.has_subtype(t))));
}

/// "Exile up to one target creature card from an opponent's graveyard. If you do, create a token that's a copy of this
/// creature" (CR 118.12, 707.2): only if a card was chosen and exiled; the copy is of this creature as it is, or as it last
/// was if it has left (CR 608.2h).
fn horrific_symbiosis(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if g.exile_all(&[card]).is_empty() { return Ok(()) }
    copy::create_token_copy_of_it(g, item, |_, copy| copy)
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_crabs_oozes_and_horrors,
        "Uchuulon's power is equal to the number of Crabs, Oozes, and/or Horrors you control.",
    )
    .lost_pt(0, 4)],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        horrific_symbiosis,
        "Horrific Symbiosis \u{2014} At the beginning of your end step, exile up to one target creature card from an opponent's graveyard. If you do, create a token that's a copy of this creature.",
    )
    .targets(&[targets::CREATURE_CARD_IN_AN_OPPONENTS_GRAVEYARD.between(0, 1)])],
    ..oracle::UCHUULON
};
