use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Whenever a player taps a snow land for mana" (CR 106.12a, 205.4g): any player's land that is snow, the player who tapped it and
/// the mana it produced carried for the ability.
fn a_player_taps_a_snow_land_for_mana(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    let (land, player, produced) = mana::land_tapped_for_mana(q, event)?;
    if !q.chars(land).supertypes.snow {
        return None;
    }
    mana::that_land_produced(land, player, produced)
}

/// "That player adds one mana of any type that land produced. That land doesn't untap during its controller's next untap step" (CR
/// 605.4a, 502.3): the mana, then the untap ban on the land if it is still on the battlefield (CR 400.7).
fn add_one_of_a_produced_type_then_it_doesnt_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    mana::add_one_mana_of_any_type_that_land_produced(g, item)?;
    if let Target::Object(land) = item.subject
        && g.is_on_battlefield(land)
    {
        g.add_effect(item.object, land, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED, a_player_taps_a_snow_land_for_mana),
        add_one_of_a_produced_type_then_it_doesnt_untap,
        "Whenever a player taps a snow land for mana, that player adds one mana of any type that land produced. That land doesn't untap during its controller's next untap step.",
    )
    .mana_ability(TriggeredMana::OneOfProduced)],
    ..oracle::WINTERS_NIGHT
};
