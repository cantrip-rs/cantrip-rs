use cantrip_api::*;
use cantrip_oracle as oracle;

/// Channel grants a special action at mana-ability times (CR 116.2c, 117.1d), including during payment. The
/// spell's continuing effect supplies the mana and survives the spell's departure (CR 106.3, 611.2a).
fn grant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ability = AbilityRef::delayed(item.ability.card, 0);
    let action = EffectKind::PlayerSpecialAction { ability, about: Target::None, timing: SpecialActionTiming::ManaAbility };
    g.add_effect(item.object, item.object, action, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], grant),
    delayed: &[life_for_mana_action(1, add(Mana::C).pool, "Pay 1 life to add {C}.")],
    ..oracle::CHANNEL
};
