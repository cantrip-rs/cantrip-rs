use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature can't be blocked by creatures with power 3 or less" (CR 509.1b): asked of each possible block as blockers are
/// declared, the blocker's current power must be more than three.
fn power_three_or_less_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).power.is_some_and(|power| power > 3)
}

/// The Adventure (CR 716), Scale Deflection: "Put two +1/+1 counters on target creature and untap it. It gains hexproof until end of
/// turn." The target is chosen as the spell is cast (CR 601.2c) and must still be legal as it resolves, or the spell does not resolve
/// (CR 608.2b). The counters come first, then the untap, then hexproof (CR 611.2a, 122.1).
fn scale_deflection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counters_on_target::<2>(g, item)?;
    effects::untap_targets(g, item)?;
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof]).0 }>(g, item)
}

pub static SCALE_DEFLECTION: CardDef = CardDef { spell: spell(&[targets::CREATURE], scale_deflection), ..oracle::SCALE_DEFLECTION };

pub static CARD: CardDef = CardDef {
    adventure: Some(&SCALE_DEFLECTION),
    block_rules: &[power_three_or_less_cant_block],
    ..oracle::DREAD_LINNORM
};

pub static EXTRA: &[&CardDef] = &[&SCALE_DEFLECTION];
