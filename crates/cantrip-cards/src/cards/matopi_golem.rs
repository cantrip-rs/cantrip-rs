use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_oracle as oracle;

const REGENERATE: &str = "Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.";

fn when_it_regenerates(g: &mut dyn Game, asker: &Asker, golem: ObjectId, _: &[Replaced]) -> Vec<Together> {
    regenerate::when_it_regenerates_this_way(g, asker, &CARD, Target::Object(golem))
}

/// "Put a -1/-1 counter on it" (CR 122.1): none if it has left the battlefield since (CR 400.7).
fn minus_one_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}"), regenerate::this_with_more, "{1}: Regenerate this creature. When it regenerates this way, put a -1/-1 counter on it.")],
    granted_replacements: &[regenerate::shield_with_more(when_it_regenerates, REGENERATE)],
    delayed: &[delayed_trigger(minus_one_counter_on_it, "When it regenerates this way, put a -1/-1 counter on it.")],
    ..oracle::MATOPI_GOLEM
};
