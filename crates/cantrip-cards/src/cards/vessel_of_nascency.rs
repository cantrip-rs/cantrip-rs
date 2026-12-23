use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "An artifact, creature, enchantment, land, or planeswalker card" (CR 205.2a): any one of these types.
fn artifact_creature_enchantment_land_or_planeswalker(chars: &Chars) -> bool {
    [CardType::Artifact, CardType::Creature, CardType::Enchantment, CardType::Land, CardType::Planeswalker]
        .into_iter()
        .any(|kind| chars.is(kind))
}

/// "{1}{G}, Sacrifice this enchantment: Reveal the top four cards of your library. You may put an artifact, creature, enchantment,
/// land, or planeswalker card from among them into your hand. Put the rest into your graveyard." (CR 701.20a, 400.3): up to one
/// card is taken, and the rest, the cards not taken, go to the graveyard. Sacrificing it is the cost, so it is already gone.
fn reveal_the_top_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::reveal_top_take_any_rest_to_graveyard(g, item.controller, item.object, 4, 1, artifact_creature_enchantment_land_or_planeswalker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(SACRIFICE_THIS),
        reveal_the_top_four,
        "{1}{G}, Sacrifice this enchantment: Reveal the top four cards of your library. You may put an artifact, creature, enchantment, land, or planeswalker card from among them into your hand. Put the rest into your graveyard.",
    )],
    ..oracle::VESSEL_OF_NASCENCY
};
