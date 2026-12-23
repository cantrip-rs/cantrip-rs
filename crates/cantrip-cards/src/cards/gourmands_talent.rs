use cantrip_api::*;
use cantrip_mechanics::statics::{self, grant_delayed_ability};
use cantrip_mechanics::{class, effects, tokens, triggers};
use cantrip_oracle as oracle;

const ARTIFACTS_ARE_FOODS: &str = "During your turn, artifacts you control are Foods in addition to their other types and have \"{2}, {T}, Sacrifice this artifact: You gain 3 life.\"";

/// "During your turn, artifacts you control ..." (CR 604.1, 613.1f): `statics::your_artifacts`, only while it is their controller's
/// turn (CR 102.1). Both layers of the effect ask it, so the Foods and the sacrifice ability turn off together on the other turn.
fn your_artifacts_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.controller(source) == q.state().turn.active && statics::your_artifacts(q, source, affected, so_far)
}

/// Layer 4 (CR 613.1d, 205.3g): "are Foods in addition to their other types" - the artifact type Food added, the artifacts keeping
/// every type, subtype and ability they have. "Foods" is a word of this Class's text (CR 612).
fn foods_too(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.with(q.words(source).subtype(Subtype::Food));
}

/// "Whenever you gain life for the first time each turn, create a 3/3 green Raccoon creature token" (CR 111.1, 603.2): one Raccoon
/// (`tokens::RACCOON`), made as the ability resolves.
fn create_a_raccoon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RACCOON, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        class::level_two("{2}{G}", "{2}{G}: Level 2"),
        triggered(
            triggers::YOU_GAIN_LIFE_FOR_THE_FIRST_TIME_EACH_TURN,
            create_a_raccoon,
            "Whenever you gain life for the first time each turn, create a 3/3 green Raccoon creature token.",
        )
        .only_if(class::level_at_least::<2>),
        class::level_three("{3}{G}", "{3}{G}: Level 3"),
        triggered(
            triggers::YOU_GAIN_LIFE_FOR_THE_FIRST_TIME_EACH_TURN,
            effects::plus_one_counter_on_each_creature_you_control,
            "Whenever you gain life for the first time each turn, put a +1/+1 counter on each creature you control.",
        )
        .only_if(class::level_at_least::<3>),
    ],
    statics: &[
        // One effect in two layers (CR 613.1d, 613.1f): what became a Food in layer 4 gets the sacrifice ability in layer 6, even if
        // this Class has lost its abilities in between (CR 613.6).
        static_ability(Layer::Type, your_artifacts_during_your_turn, foods_too, ARTIFACTS_ARE_FOODS),
        static_ability(Layer::Ability, your_artifacts_during_your_turn, grant_delayed_ability, ARTIFACTS_ARE_FOODS).continues(),
    ],
    delayed: &[ability(
        cost("{2}, {T}").and(SACRIFICE_THIS),
        effects::gain_three_life,
        "{2}, {T}, Sacrifice this artifact: You gain 3 life.",
    )],
    ..oracle::GOURMANDS_TALENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::RACCOON];
