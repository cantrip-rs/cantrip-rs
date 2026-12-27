use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You gain shroud until end of turn." (CR 702.18a): no spell or ability can target you, your own included. What is already on the
/// stack aimed at you finds its target illegal as it resolves (CR 608.2b).
fn you_gain_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::PlayerShroud, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], you_gain_shroud),
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    ..oracle::GILDED_LIGHT
};
