use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// All the damage dealt to this creature at the next one time (CR 614.9, 120.4).
fn redirect_the_next_hit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(into) = redirection::legal_target(g, item, 0) {
        redirection::this_turn(g, item, 0, item.object, Target::Object(item.object), into);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{R}{W}"), redirect_the_next_hit,
        "{2}{R}{W}: The next time damage would be dealt to this creature this turn, that damage is dealt to any target instead.")
        .targets(&[targets::ANY])],
    granted_replacements: &[redirection::next_time(redirection::to_whom_it_names,
        "The next time damage would be dealt to this creature this turn, that damage is dealt to any target instead.")],
    ..oracle::MIRRORWOOD_TREEFOLK
};
