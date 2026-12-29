use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "... it deals half that damage, rounded down, ... instead" (CR 614.1a, 107.1a): 1 becomes none. It prevents nothing (the ruling).
fn half_that_damage_rounded_down(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount /= 2;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::source_would_deal_damage,
        half_that_damage_rounded_down,
        "deals half that damage, rounded down, instead",
    )],
    ..oracle::GHOSTS_OF_THE_INNOCENT
};
