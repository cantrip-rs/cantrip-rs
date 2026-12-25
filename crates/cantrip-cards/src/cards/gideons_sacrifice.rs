use cantrip_api::*;
use cantrip_mechanics::{choose, redirection, select};
use cantrip_oracle as oracle;

/// "Choose a creature or planeswalker you control." (CR 608.2d): as the spell resolves, no target; with none there is nothing to deal the
/// damage to instead. The redirection is of damage to any permanent you control as it would be dealt, and leaves the damage where it is
/// once the chosen permanent is gone (CR 614.9).
fn sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let candidates: Vec<ObjectId> = g.state().battlefield().iter().copied()
        .filter(|&id| g.controller(id) == item.controller && (g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker)))
        .collect();
    let rule = select::cards(select::exactly(1)).called("creature or planeswalker you control");
    if let Some(&chosen) = choose::select(g, item.controller, item.object, Purpose::Choose, candidates, rule)?.first() {
        redirection::this_turn(g, item, 0, chosen, Target::None, Target::Object(chosen));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], sacrifice),
    granted_replacements: &[redirection::all_damage(redirection::to_you_or_your_other_permanents,
        "All damage that would be dealt this turn to you and permanents you control is dealt to the chosen permanent instead (if it's still on the battlefield).")],
    ..oracle::GIDEONS_SACRIFICE
};
