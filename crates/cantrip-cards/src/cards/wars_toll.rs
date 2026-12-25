use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Tap all lands that player controls" (CR 701.26a): that player, the opponent who tapped the land, in `data[0]`; the lands they
/// control as this resolves, tapped together.
fn tap_all_lands_that_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut lands = g.permanents_of(PlayerId(item.data[0] as u8));
    lands.retain(|&id| g.chars(id).is(CardType::Land));
    g.tap_together(&lands);
    Ok(())
}

/// "All creatures that opponent controls": the attacking player's, where that is an opponent of this enchantment's controller.
fn an_opponent_controls_it(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    let controller = q.controller(creature);
    q.state().opponents(asker.controller).any(|p| p == controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED_FOR_MANA, mana::an_opponent_taps_a_land_for_mana),
        tap_all_lands_that_player_controls,
        "Whenever an opponent taps a land for mana, tap all lands that player controls.",
    )],
    // "If a creature an opponent controls attacks, all creatures that opponent controls attack if able" (CR 508.1d).
    attack_requirements_if_any: &[an_opponent_controls_it],
    ..oracle::WARS_TOLL
};
