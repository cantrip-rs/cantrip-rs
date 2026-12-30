use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::creature_you_control_deals_combat_damage_to_player;
use cantrip_oracle as oracle;

/// "Tap all lands that player controls and untap all lands you control" (CR 701.26a-b): the lands of the damaged player, then
/// every land of the ability's controller, each set at once.
fn tap_theirs_untap_yours(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    effects::untap_all_lands_you_control(g, item)
}

/// One trigger for each player the combat damage step's creatures damaged, however many dealt it (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player),
        tap_theirs_untap_yours,
        "Whenever one or more creatures you control deal combat damage to a player, tap all lands that player controls and untap all lands you control.",
    )
    .sums_per_subject()],
    ..oracle::NATURES_WILL
};
