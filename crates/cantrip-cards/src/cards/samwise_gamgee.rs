use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::tokens::{self, FOOD};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Target historic card from your graveyard" (CR 700.6): an artifact, legendary or Saga card of any type.
fn historic_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[]) && matches!(t, Target::Object(id) if triggers::is_historic_chars(&q.chars(id)))
}

/// "Whenever another nontoken creature you control enters, create a Food token" (CR 603.6a, 111.10b): a creature that is
/// not a token, entering under your control, other than this one. `tokens::create_a_food_token` makes the Food.
/// Arni, Humble Scribe and Anafenza, Kin-Tree Spirit print the same trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(
                EventMask::ZONE_CHANGE,
                triggers::another_nontoken_you_control_enters::<{ triggers::CREATURE_TYPE }>,
            ),
            tokens::create_a_food_token,
            "Whenever another nontoken creature you control enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        ability(
            sacrifice(3, filters::food),
            effects::return_first_target_to_hand,
            "Sacrifice three Foods: Return target historic card from your graveyard to your hand. (Artifacts, legendaries, and Sagas are historic.)",
        )
        .targets(&[target(historic_card_in_your_graveyard)]),
    ],
    ..oracle::SAMWISE_GAMGEE
};

/// The Food token the first ability makes and the cost of the second sacrifices (CR 111.10b).
pub static EXTRA: &[&CardDef] = &[&FOOD];
