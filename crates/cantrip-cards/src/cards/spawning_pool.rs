use cantrip_api::*;
use cantrip_mechanics::{lands, mana, regenerate};
use cantrip_oracle as oracle;

/// "{1}{B}: This land becomes a 1/1 black Skeleton creature with "{B}: Regenerate this creature" until end of turn. It's still a land."
/// (CR 613.1d, 613.1f, 613.4b): the regeneration ability is the one the card's delayed list holds, granted for the turn (CR 701.19a).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ability = Some(AbilityRef::delayed(item.ability.card, 0));
    lands::becomes_creature_with_ability_until_end_of_turn(g, item, (1, 1), ColorSet::of(Color::Black), Subtype::Skeleton, Keywords::NONE, ability);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(cost("{1}{B}"), becomes_creature, "{1}{B}: This land becomes a 1/1 black Skeleton creature with \"{B}: Regenerate this creature\" until end of turn. It's still a land. (If it regenerates, the next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)"),
    ],
    delayed: &[ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature.")],
    ..oracle::SPAWNING_POOL
};
