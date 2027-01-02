use cantrip_api::*;
use cantrip_mechanics::{mana, triggers};
use cantrip_oracle as oracle;

/// "That player adds one mana of any type that land produced. Then that land deals 1 damage to that player." The land is the
/// trigger's subject (`mana::that_land_produced`), and the player who tapped it is in `data[0]`. Its mana is added first, and
/// the damage follows it (CR 605.4a): the land is the source (CR 120.3).
fn add_mana_then_land_deals_one_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    mana::add_one_mana_of_any_type_that_land_produced(g, item)?;
    g.end_sentence();
    if let Target::Object(land) = item.subject {
        let player = PlayerId(item.data[0] as u8);
        g.damage(land, Target::Player(player), 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED, mana::a_player_taps_a_land_for_mana),
        add_mana_then_land_deals_one_damage,
        "Whenever a player taps a land for mana, if this creature is tapped, that player adds one mana of any type that land produced. Then that land deals 1 damage to that player.",
    )
    .condition(triggers::this_is_tapped)
    .mana_ability(TriggeredMana::OneOfProduced)],
    ..oracle::BARBFLARE_GREMLIN
};
