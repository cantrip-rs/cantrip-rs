use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_mechanics::triggers::{activated_ability_on_stack, activation};
use cantrip_mechanics::delayed;
use cantrip_oracle as oracle;

/// "When you next activate an exhaust ability that isn't a mana ability" (CR 702.177a, 602.2, 605.1a, 603.2): an ability of
/// this ability's controller that has exhaust and uses the stack, about that ability on the stack (to copy it).
fn you_activate_an_exhaust_ability_that_isnt_a_mana_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, def) = activation(q, event)?;
    if player != me.controller || !def.exhaust || def.is_mana_ability() {
        return None;
    }
    Fired::about(activated_ability_on_stack(q, event)?)
}

const COPY_IT: AbilityDef = triggered(
    when_asked(EventMask::ABILITY_ACTIVATED, you_activate_an_exhaust_ability_that_isnt_a_mana_ability),
    copy::copy_the_activated_ability,
    "When you next activate an exhaust ability that isn't a mana ability this turn, copy it. You may choose new targets for the copy.",
);

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_n(Mana::C, 2).only_for(ManaRestriction::ABILITIES), "{T}: Add {C}{C}. Spend this mana only to activate abilities."),
        ability(
            cost("{2}, {T}"),
            delayed::watch_for_the_next::<0>,
            "{2}, {T}: When you next activate an exhaust ability that isn't a mana ability this turn, copy it. You may choose new targets for the copy.",
        ),
    ],
    delayed: &[COPY_IT],
    ..oracle::PIT_AUTOMATON
};
