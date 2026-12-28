use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever Smaug is dealt noncombat damage" (CR 120.2, 120.3): damage to this creature from any source that is not combat damage.
/// Combat damage, whatever its source, does not count.
fn to_this_noncombat(_: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    !dealt.combat && dealt.target == Target::Object(me.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(to_this_noncombat),
        tokens::create_that_many_treasures,
        "Whenever Smaug is dealt noncombat damage, create that many Treasure tokens.",
    )],
    ..oracle::SMAUG_THE_IMPENETRABLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
