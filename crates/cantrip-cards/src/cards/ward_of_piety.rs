use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature" is the one this Aura is attached to as the ability resolves, or was as it left (CR 608.2h).
fn redirect_the_next_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Some(creature), Some(into)) = (g.obj(item.object).attached_to, redirection::legal_target(g, item, 0)) {
        redirection::next_damage_this_turn(g, item, 0, creature, Target::Object(creature), into, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(cost("{1}{W}"), redirect_the_next_one,
        "{1}{W}: The next 1 damage that would be dealt to enchanted creature this turn is dealt to any target instead.")
        .targets(&[targets::ANY])],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next 1 damage that would be dealt to enchanted creature this turn is dealt to any target instead.")],
    ..oracle::WARD_OF_PIETY
};
