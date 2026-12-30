use cantrip_api::*;
use cantrip_oracle as oracle;

/// The creature spells the permission covers (CR 702.8a): creature cards only.
const CREATURE_SPELLS: TypeSet = TypeSet::of(&[CardType::Creature]);

/// "You may cast creature spells this turn as though they had flash." (CR 702.8a, 611.2c): a permission for its controller
/// for the rest of the turn, kept by the player rather than by this land, so it lasts after the land is tapped.
fn creature_spells_have_flash_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::CastAsThoughFlash(CREATURE_SPELLS), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}").and(TAP), creature_spells_have_flash_this_turn, "{2}, {T}: You may cast creature spells this turn as though they had flash."),
    ],
    ..oracle::WINDING_CANYONS
};
