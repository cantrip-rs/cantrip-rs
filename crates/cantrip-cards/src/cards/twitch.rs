use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "You may tap or untap target artifact, creature, or land. Draw a card." (CR 608.2d, 701.26, 121.1): the choice to tap, untap
/// or do nothing is made as the spell resolves; then the controller draws one card.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    choose::may_tap_or_untap_target(g, item, card)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_OR_LAND], effect),
    labels: choose::TAP_OR_UNTAP,
    ..oracle::TWITCH
};
