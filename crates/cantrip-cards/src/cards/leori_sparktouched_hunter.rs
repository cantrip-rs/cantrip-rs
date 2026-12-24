use cantrip_api::*;
use cantrip_mechanics::{chosen_type, copy, triggers};
use cantrip_oracle as oracle;

/// "Choose a planeswalker type. Until end of turn, whenever you activate an ability of a planeswalker of that type, ..." (CR 608.2d,
/// 603.7b): the type is chosen as the ability resolves and is the delayed ability's own, which triggers every time until the turn ends,
/// whether or not Leori is still there.
fn choose_a_type_to_copy_for(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = chosen_type::planeswalker_type_now(g, item.controller, item.object)?;
    let this = AbilityRef::delayed(item.ability.card, 0);
    g.delayed_trigger_carrying(DelayedWhen::ThisTurn, item.object, item.controller, this, Target::None, ChosenValue::Subtype(chosen));
    Ok(())
}

/// "Whenever you activate an ability of a planeswalker of that type" (CR 602.2, 606.2): any activated ability, not only a loyalty
/// ability, of a planeswalker with the chosen type, with the ability on the stack as the subject. A mana ability has none there
/// to copy (CR 605.3b).
fn you_activate_an_ability_of_that_type(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (object, player, _) = triggers::activation(q, event)?;
    let chosen = q.delayed_chosen()?.subtype()?;
    let chars = q.chars(object);
    if player != me.controller || !chars.is(CardType::Planeswalker) || !chars.has_subtype(chosen) {
        return None;
    }
    Fired::about(triggers::activated_ability_on_stack(q, event)?)
}

/// Flying and vigilance are core keywords read from its characteristics.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        choose_a_type_to_copy_for,
        "Whenever Leori deals combat damage to a player, choose a planeswalker type. Until end of turn, whenever you activate an ability of a planeswalker of that type, copy that ability. You may choose new targets for the copies.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_activate_an_ability_of_that_type),
        copy::copy_the_activated_ability,
        "whenever you activate an ability of a planeswalker of that type, copy that ability. You may choose new targets for the copies.",
    )],
    ..oracle::LEORI_SPARKTOUCHED_HUNTER
};
