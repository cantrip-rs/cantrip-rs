use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

const REGENERATE: &str = "Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.";

fn when_it_regenerates(g: &mut dyn Game, asker: &Asker, golem: ObjectId, _: &[Replaced]) -> Vec<Together> {
    regenerate::when_it_regenerates_this_way(g, asker, &CARD, Target::Object(golem))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), regenerate::this_with_more, "{1}: Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.")],
    granted_replacements: &[regenerate::shield_with_more(when_it_regenerates, REGENERATE)],
    delayed: &[delayed_trigger(
        effects::counters_on_self::<{ CounterKind::MinusOne as usize }, 1>,
        "When it regenerates this way, put a -1/-1 counter on it.",
    )],
    ..oracle::MATOPI_GOLEM
};
