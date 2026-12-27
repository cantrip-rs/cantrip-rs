use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Untap target creature and gain control of it until end of turn. That creature gains haste until end of turn. If {W} was spent to
/// cast this spell, the creature gains "Whenever this creature deals combat damage, you gain that much life" until end of turn."
/// (CR 608.2c, 611.2a, 613.1b, 702.10): untapped first, while its old controller still controls it. The {W} is read from the mana
/// spent on this spell (CR 601.2h), whatever part of the cost it paid. The granted ability is the card's delayed ability 0. Nothing at
/// all if the target is no longer legal (CR 608.2b).
fn untap_steal_and_maybe_grant_lifegain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = effects::untap_gain_control_and_haste(g, item) else { return Ok(()) };
    g.end_sentence();
    if g.obj(item.object).spent.get(Mana::W) > 0 {
        let granted = EffectKind::AddAbility(AbilityRef::delayed(g.card_id(&CARD), 0));
        g.add_effect(item.object, creature, granted, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], untap_steal_and_maybe_grant_lifegain),
    delayed: &[triggered(
        triggers::THIS_DEALS_COMBAT_DAMAGE,
        effects::gain_matched_damage_life,
        "Whenever this creature deals combat damage, you gain that much life.",
    )
    .damage_amount()],
    ..oracle::FLASH_CONSCRIPTION
};
