use cantrip_api::*;
use cantrip_mechanics::{damage_target, lands, statics, targets};
use cantrip_oracle as oracle;

/// "This creature deals damage equal to the number of Goblins that entered the battlefield under your control this turn to any
/// target" (CR 120.3, 603.6a, 608.2h): counted as the ability resolves from the turn's history, each Goblin permanent as it
/// entered (the controller and subtypes `Event::Entered` holds) under the control of this ability's controller, tokens and
/// noncreature Goblins included, whatever has happened to it since and whether or not it is still on the battlefield (the
/// ruling of 2021-07-23). The word "Goblins" is read through the words of this card's text (CR 612.2). No Goblin deals no
/// damage (CR 120.8), and a target no longer legal is dealt none (CR 608.2b).
fn damage_for_goblins_that_entered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let entered = g.history().entered().filter(|e| e.controller == item.controller && e.chars(g).has_subtype(goblin)).count();
    damage_target(g, item, 0, entered as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>,
        statics::plus_pt::<1, 1>,
        "Other Goblins you control get +1/+1.",
    )],
    abilities: &[ability(
        cost("{R}").and(TAP),
        damage_for_goblins_that_entered,
        "{R}, {T}: This creature deals damage equal to the number of Goblins that entered the battlefield under your control this turn to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HOBGOBLIN_BANDIT_LORD
};
