use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE;
use cantrip_oracle as oracle;

/// "If noncombat damage would be dealt to you" (CR 615.1): noncombat damage, from any source, dealt to the controller of Purity.
fn noncombat_damage_to_you(_: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    !d.combat && d.target == Target::Player(asker.controller)
}

/// "You gain life equal to the damage prevented this way" (CR 615.5, 119.3): one gain, of what the effect took from all the damage
/// of the event - nothing for damage that can't be prevented, which is dealt all the same (CR 615.12).
fn gain_life_equal_to_damage_prevented(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let amount_of = |p: Proposal| if let Proposal::Damage(d) = p { d.amount } else { 0 };
    let prevented: u32 = damage.iter().map(|r| amount_of(r.before) - amount_of(r.after)).sum();
    vec![Together::Life { player: asker.controller, amount: prevented as i32 }]
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE, effects::shuffle_this_into_its_owners_library, "When Purity is put into a graveyard from anywhere, shuffle it into its owner's library.")],
    preventions: &[PreventionDef {
        hint: "prevents noncombat damage dealt to you, and you gain that much life",
        applies: noncombat_damage_to_you,
        amount: PreventionAmount::All,
        then: Some(gain_life_equal_to_damage_prevented),
    }],
    ..oracle::PURITY
};
