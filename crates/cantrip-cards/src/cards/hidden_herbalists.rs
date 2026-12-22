use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, add {G}{G}."
/// CR 207.2c: revolt is an ability word, so the trigger is an ordinary enters-the-battlefield trigger with an intervening-if
/// condition (CR 603.4), checked on entering and again on resolution. CR 106.4: mana added by a resolving ability goes into
/// the mana pool and empties at the end of the step or phase.
fn add_gg(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::G, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        add_gg,
        "Revolt \u{2014} When this creature enters, if a permanent left the battlefield under your control this turn, add {G}{G}.",
    )
    .condition(history::disappear)],
    ..oracle::HIDDEN_HERBALISTS
};
