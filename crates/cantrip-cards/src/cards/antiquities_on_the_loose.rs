use cantrip_api::*;
use cantrip_mechanics::{cast_from_outside_your_hand, effects, flashback, lands, tokens};
use cantrip_oracle as oracle;

/// "Create two 2/2 red and white Spirit creature tokens. Then if this spell was cast from anywhere other than your hand, put a
/// +1/+1 counter on each Spirit you control": the Spirits it has just made and every other, at once (CR 608.2, 101.4). Where it
/// was cast from is the zone recorded on the spell (CR 601.2a), and "your hand" its controller's own (CR 109.5, 400.3,
/// `cast_from_outside_your_hand`), so a card of another player's hand, or one taken over on the stack after its owner cast it from
/// theirs, was cast from elsewhere. A copy an effect makes was never cast (CR 707.10), so it was not cast from anywhere and the
/// condition is false; a copy that is cast was cast like any spell.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SPIRIT_2_2_RED_WHITE, 2)?;
    g.end_sentence();
    if cast_from_outside_your_hand(g, item.object, item.controller) {
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Spirit) }>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[flashback::way(cost("{4}{W}{W}"), "Flashback {4}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    ..oracle::ANTIQUITIES_ON_THE_LOOSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_2_2_RED_WHITE];
