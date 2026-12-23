use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Your life total becomes 5" (CR 119.5): its controller gains or loses the difference.
fn your_life_total_becomes_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_life_total(item.controller, 5);
    Ok(())
}

/// "Creatures without flying can't attack you." (CR 508.1c): "you" is this enchantment's controller and not a planeswalker or battle of
/// theirs, which any creature may still attack.
fn only_flyers_attack_you(q: &dyn Query, me: &Asker, attacker: ObjectId, defender: Target) -> bool {
    defender != Target::Player(me.controller) || q.chars(attacker).has(Keyword::Flying)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::damage_first_target::<5>, "At the beginning of your upkeep, this enchantment deals 5 damage to any target.")
            .targets(&[targets::ANY]),
        triggered(triggers::EACH_END_STEP, your_life_total_becomes_five, "At the beginning of each end step, your life total becomes 5."),
    ],
    attack_rules: &[only_flyers_attack_you],
    ..oracle::FORM_OF_THE_DRAGON
};
