use cantrip_api::*;
use cantrip_mechanics::{effects, undying};
use cantrip_oracle as oracle;

/// "Add {U} for each counter on Nardole" (CR 106.4, 122.1): counters of every kind, counted as the ability resolves, possibly
/// none; all of it only for noncreature spells (CR 106.6).
fn add_per_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let counters = effects::counters_on(g, asker.source);
    if counters > 0 {
        g.add_restricted_mana(asker.controller, Mana::U, counters, ManaRestriction::NONCREATURE_SPELLS);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_by(add_per_counter).only_for(ManaRestriction::NONCREATURE_SPELLS),
            "{T}: Add {U} for each counter on Nardole. Spend this mana only to cast noncreature spells.",
        ),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::NARDOLE_RESOURCEFUL_CYBORG
};
