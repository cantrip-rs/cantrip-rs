use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, sacrifice this enchantment and you lose 8 life" (CR 701.21a, 119.3): the source is
/// sacrificed by its controller, and that controller loses 8 life.
fn sacrifice_this_and_lose_eight_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_self(g, item)?;
    effects::you_lose_life::<8>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            sacrifice_this_and_lose_eight_life,
            "At the beginning of your end step, sacrifice this enchantment and you lose 8 life.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::a_card_is_put_into_your_graveyard),
            effects::target_player_gains_control_of_this,
            "Whenever another card is put into your graveyard from anywhere, target opponent gains control of this enchantment.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::MEASURE_OF_WICKEDNESS
};
