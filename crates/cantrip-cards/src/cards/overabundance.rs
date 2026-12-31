use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "That player adds one mana of any type that land produced, and this enchantment deals 1 damage to the player" (CR 605.1b,
/// 605.4a): a triggered mana ability, so it all happens at once as the land's mana ability does.
fn a_mana_and_1_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = PlayerId(item.data[0] as u8);
    mana::add_one_mana_of_any_type_that_land_produced(g, item)?;
    g.damage(item.object, Target::Player(player), 1);
    Ok(())
}

/// A land tapped for mana that produces none triggers nothing (CR 106.12a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED, mana::a_player_taps_a_land_for_mana),
        a_mana_and_1_damage,
        "Whenever a player taps a land for mana, that player adds one mana of any type that land produced, and this enchantment deals 1 damage to the player.",
    )
    .mana_ability(TriggeredMana::OneOfProduced)],
    ..oracle::OVERABUNDANCE
};
