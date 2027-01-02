use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control};
use cantrip_oracle as oracle;

/// "Each opponent discards two cards. If you control a Vampire, each opponent loses 2 life and you gain 2 life." (CR 701.9,
/// 608.2c): the discard is done first, and the second sentence follows it in written order. The Vampire check reads the
/// battlefield as the spell resolves, so a Vampire that has already left is not counted.
fn each_opponent_discards_two_then_drains_two_if_you_control_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_discards_cards::<2>(g, item)?;
    g.end_sentence();
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    if permanents_with_subtype_you_control(g, item.controller, vampire) > 0 {
        effects::each_opponent_loses_life_you_gain_life::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], each_opponent_discards_two_then_drains_two_if_you_control_a_vampire),
    ..oracle::ARTERIAL_FLOW
};
