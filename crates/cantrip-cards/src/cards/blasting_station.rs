use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Untap", "untap it?", "", "Untap", "Leave it tapped");

/// "You may untap this artifact", asked as the ability resolves (CR 608.2d).
fn may_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        g.untap(item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(sacrifice(1, targets::filters::creature)), effects::damage_first_target::<1>, "{T}, Sacrifice a creature: Blasting Station deals 1 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(triggers::CREATURE_ENTERS, may_untap, "Whenever a creature enters, you may untap Blasting Station."),
    ],
    ..oracle::BLASTING_STATION
};
