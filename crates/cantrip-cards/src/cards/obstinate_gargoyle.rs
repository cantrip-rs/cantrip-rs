use cantrip_api::*;
use cantrip_mechanics::modified::is_modified_in_layers;
use cantrip_mechanics::persist;
use cantrip_mechanics::statics::have_flying;
use cantrip_oracle as oracle;

/// "This creature ... as long as it's modified" (CR 700.9, 604.1, 613.1f): the source while a counter, an Equipment or an Aura its
/// controller controls is on it, re-asked on every pass, so it has flying from the moment it is modified and loses it with the last
/// modification.
fn itself_while_modified(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && is_modified_in_layers(q, source)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
        Layer::Ability,
        itself_while_modified,
        have_flying,
        "This creature has flying as long as it's modified. (Equipment, Auras you control, and counters are modifications.)",
    ),
    ],
    abilities: &[
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::OBSTINATE_GARGOYLE
};
