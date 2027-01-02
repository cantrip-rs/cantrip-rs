use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Lacerate Flesh deals 4 damage to target creature. Create a number of Blood tokens equal to the amount of excess damage dealt to
/// that creature this way." (CR 120.4a, 608.2c): the excess is what the damage procedure found above lethal damage once prevention,
/// replacement, damage already marked and deathtouch were applied, so the Blood tokens are counted from the damage actually dealt.
/// With the creature an illegal target the spell does not resolve (CR 608.2b); with no excess dealt there are no tokens.
fn damage_then_blood_tokens_equal_to_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = item.target(0);
    let excess = g.damage_result(item.object, target, 4).excess_to(target);
    g.end_sentence();
    tokens::create_by_rule(g, item.controller, &tokens::BLOOD, excess, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_then_blood_tokens_equal_to_excess),
    ..oracle::LACERATE_FLESH
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
