use cantrip_api::*;
use cantrip_mechanics::{statics, triggers, unearth};
use cantrip_oracle as oracle;

const WARD: &str = "Ward—Sacrifice a permanent. (Whenever this becomes the target of a spell or ability an opponent controls, counter it unless that player sacrifices a permanent.)";

/// "Permanents you control" (CR 613.1f, layer 6), by control and not ownership, this one included.
fn permanents_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.controller(affected) == q.controller(source)
}

/// "Each artifact card in your graveyard" (CR 404.2, 109.2a): an artifact card in the graveyard of this permanent's controller.
fn artifact_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.state().obj(source).controller) && so_far.is(CardType::Artifact)
}

/// The ward grant is `delayed` ability 1, the granted unearth is ability 2, and the exile at the next end step is ability 0.
pub static CARD: CardDef = CardDef {
    delayed: &[
        unearth::EXILE,
        triggers::ward_sacrifice::<1>(WARD),
        unearth::ability(mana("{1}{B}{R}"), "Unearth {1}{B}{R}"),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            permanents_you_control,
            statics::has_delayed_ability::<1>,
            "Permanents you control have \"Ward—Sacrifice a permanent.\"",
        ),
        static_ability(
            Layer::Ability,
            artifact_card_in_your_graveyard,
            statics::has_delayed_ability::<2>,
            "Each artifact card in your graveyard has unearth {1}{B}{R}.",
        )
        .everywhere(),
    ],
    ..oracle::MISHRA_TAMER_OF_MAK_FAWA
};
