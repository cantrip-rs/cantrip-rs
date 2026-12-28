use cantrip_api::*;
use cantrip_mechanics::{effects, hand, select, targets, triggers};
use cantrip_oracle as oracle;

/// "You may put a land card from your hand or graveyard onto the battlefield tapped." (CR 608.2d, 614.1c): chosen as it resolves,
/// or none. It is not a land play (CR 305.2).
fn may_put_a_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_from_hand_or_graveyard_onto_battlefield_tapped(g, item.controller, item.object, select::LAND_CARD)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::minus_one_counters_on_target::<1>, "When this creature enters, put a -1/-1 counter on target creature.")
            .targets(&[targets::CREATURE]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_with_counter_dies::<{ CounterKind::MinusOne as usize }>),
            may_put_a_land_tapped,
            "Whenever a creature with a -1/-1 counter on it dies, you may put a land card from your hand or graveyard onto the battlefield tapped.",
        ),
    ],
    ..oracle::DREAD_TILLER
};
