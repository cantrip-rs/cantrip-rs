use cantrip_api::*;
use cantrip_oracle as oracle;

/// "As long as Quicksilver is tapped, you may cast spells as though they had flash" (CR 601.3b, 611.3a): a rule of its controller
/// that holds only while Quicksilver itself is tapped (read from the object as it is when the spell is cast).
fn spells_you_cast_while_tapped(q: &dyn Query, asker: &Asker, _: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.state().obj(asker.source).tapped
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[spells_you_cast_while_tapped],
    ..oracle::QUICKSILVER_SPEEDSTER
};
