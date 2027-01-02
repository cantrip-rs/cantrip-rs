use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

static SACRIFICE: Question =
    Question::new("SacrificeMortalObstinacy", "sacrifice {source}?", "If you do, destroy the chosen enchantment", "Sacrifice", "Don't sacrifice");

/// "You may sacrifice this Aura. If you do, destroy target enchantment" (CR 608.2c-d, 701.21a, 701.8a): decided as the ability
/// resolves; an Aura no longer on the battlefield can't be sacrificed (the ruling). "If you do" is no "when you do" (CR 603.12).
fn sacrifice_and_destroy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // Targets are checked as resolution begins, before the sacrifice.
    let victim = targets::object(g, item, 0);
    if g.can_sacrifice(item.controller, item.object)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(item.controller, &[item.object]).is_empty()
    {
        g.end_sentence();
        if let Some(victim) = victim {
            g.destroy(victim);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        sacrifice_and_destroy,
        "Whenever enchanted creature deals combat damage to a player, you may sacrifice this Aura. If you do, destroy target enchantment.",
    )
    .targets(&[targets::ENCHANTMENT])],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    ..oracle::MORTAL_OBSTINACY
};
