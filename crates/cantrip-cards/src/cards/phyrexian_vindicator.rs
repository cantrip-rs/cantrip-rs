use cantrip_api::*;
use cantrip_mechanics::{damage_target, prevention, targets};
use cantrip_oracle as oracle;

/// "When damage is prevented this way, this creature deals that much damage to any other target." (CR 603.12, 615.5): one
/// reflexive ability for the damage prevented of one event, from however many sources (CR 615.13); none where nothing was
/// prevented, as of damage that can't be (CR 615.12).
fn deal_that_much(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let prevented = prevention::prevented_this_way(damage);
    if prevented > 0 {
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(asker.source, asker.controller, AbilityRef::delayed(this, 0), Target::None, prevented);
    }
    Vec::new()
}

fn damage_any_other_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents the damage, and then this creature deals that much damage to any other target",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(deal_that_much),
    }],
    delayed: &[delayed_trigger(damage_any_other_target, "When damage is prevented this way, this creature deals that much damage to any other target.")
        .targets(&[targets::ANY_OTHER_TARGET])],
    ..oracle::PHYREXIAN_VINDICATOR
};
