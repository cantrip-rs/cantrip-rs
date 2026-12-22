use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeFlaxenIntruder",
    "sacrifice this creature?",
    "Destroy target artifact or enchantment",
    "Sacrifice",
    "Don't sacrifice",
);

/// "Whenever this creature deals combat damage to a player, you may sacrifice it. When you do, destroy target artifact or
/// enchantment" (CR 603.12, 701.21a, 608.2c): the sacrifice is asked as the trigger resolves, and the reflexive trigger exists
/// only if this creature was really sacrificed (CR 603.12); its target is chosen as it goes on the stack.
fn sacrifice_to_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.can_sacrifice(item.controller, item.object)
        || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        || g.sacrifice(item.controller, &[item.object]).is_empty()
    {
        return Ok(());
    }
    let this = g.card_id(&CARD);
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    Ok(())
}

/// The Adventure, Welcome Home: "Create three 2/2 green Bear creature tokens."
fn create_three_bears(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BEAR, 3)?;
    Ok(())
}

pub static WELCOME_HOME_CARD: CardDef = CardDef {
    spell: spell(&[], create_three_bears),
    ..oracle::WELCOME_HOME
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        sacrifice_to_destroy,
        "Whenever this creature deals combat damage to a player, you may sacrifice it. When you do, destroy target artifact or enchantment.",
    )],
    delayed: &[delayed_trigger(effects::destroy_first_target, "When you do, destroy target artifact or enchantment.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])],
    adventure: Some(&WELCOME_HOME_CARD),
    ..oracle::FLAXEN_INTRUDER
};

pub static EXTRA: &[&CardDef] = &[&WELCOME_HOME_CARD, &tokens::BEAR];
