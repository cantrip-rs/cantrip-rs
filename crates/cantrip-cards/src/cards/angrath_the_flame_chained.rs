use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap it. It gains haste until end of turn. Sacrifice it at the beginning of
/// the next end step if it has mana value 3 or less." (CR 603.7): the mana value is asked only as the delayed ability resolves (the
/// ruling), so it is set up whatever the creature's is.
fn borrow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = effects::gain_control_untap_haste(g, item) {
        delayed::at_next_end_step_about(g, item, 0, &[creature]);
    }
    Ok(())
}

/// "Sacrifice it ... if it has mana value 3 or less" (CR 701.21a): by the ability's controller, who can sacrifice it only while
/// they control it.
fn sacrifice_it_if_small(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let small: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&id| g.is_on_battlefield(id) && g.mana_value(id) <= 3).collect();
    g.sacrifice(item.controller, &small);
    Ok(())
}

/// "Each opponent loses life equal to the number of cards in their graveyard." (CR 119.3, 608.2h).
fn graveyards_burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> =
        g.state().opponents(item.controller).map(|opponent| (opponent, g.state().graveyard_cards(opponent).count() as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::each_opponent_discards_a_card_and_loses_life::<2>, "+1: Each opponent discards a card and loses 2 life."),
        ability(
            loyalty(-3),
            borrow,
            "\u{2212}3: Gain control of target creature until end of turn. Untap it. It gains haste until end of turn. Sacrifice it at the beginning of the next end step if it has mana value 3 or less.",
        )
        .targets(&[targets::CREATURE]),
        ability(loyalty(-8), graveyards_burn, "\u{2212}8: Each opponent loses life equal to the number of cards in their graveyard."),
    ],
    delayed: &[delayed_trigger(sacrifice_it_if_small, "Sacrifice it at the beginning of the next end step if it has mana value 3 or less.")],
    ..oracle::ANGRATH_THE_FLAME_CHAINED
};
