use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The total to divide as the spell is cast (CR 601.2d).
fn meteor_shower_deals_x_plus_divided_total(_: &dyn Query, _: &Asker, x: u32) -> u32 {
    x + 1
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ANY.between(0, TargetSpec::ANY_NUMBER)],
        effects::damage_divided_among_targets,
    ),
    divide: Some(Divide {
        total: TargetSpec::COUNTED,
        reads: Some(meteor_shower_deals_x_plus_divided_total),
    }),
    ..oracle::METEOR_SHOWER
};
