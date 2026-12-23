use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Add {R} for each attacking creature you control. Until end of turn, attacking creatures you control gain '{R}: This
/// creature gets +1/+0 until end of turn.'" The attackers are the ones its controller has as the spell resolves (CR
/// 611.2c): one red mana for each, and each granted the card's delayed ability 0 (the pump below) until end of turn.
/// Only creatures attack (CR 506.3, 506.4), so no card type is asked for. An opponent's attackers are neither counted nor granted.
fn mana_for_attackers_and_grant_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.is_attacking(id)).collect();
    g.add_mana(item.controller, Mana::R, attackers.len() as u32);
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &attackers {
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], mana_for_attackers_and_grant_pump),
    // The granted ability (the card's delayed ability 0): the creature it is on gets +1/+0 for {R}.
    delayed: &[ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn.")],
    ..oracle::DRAGONRAGE
};
