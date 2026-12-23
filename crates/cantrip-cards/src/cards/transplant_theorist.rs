use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // One ability (CR 603.6a, 700.7): this creature whatever it is as it enters, or another artifact you control.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ARTIFACT }>),
            effects::may_draw_then_discard,
            "Whenever this creature or another artifact you control enters, you may draw a card. If you do, discard a card.",
        ),
        ability(cost("{2}"), library::put_first_target_on_the_bottom, "{2}: Put target card from your graveyard on the bottom of your library.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::TRANSPLANT_THEORIST
};
