use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Other tapped creatures you control" (CR 613.1f): `statics::other_creatures_you_control` that are tapped as the layers
/// are worked out, whether or not Saryth is (the ruling).
fn other_tapped_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).tapped && statics::other_creatures_you_control(q, source, affected, so_far)
}

/// "Other untapped creatures you control" (CR 613.1f), as above.
fn other_untapped_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !q.state().obj(affected).tapped && statics::other_creatures_you_control(q, source, affected, so_far)
}

/// "Another target creature or land you control" (CR 115.1, 109.5): `targets::CREATURE_OR_LAND_YOU_CONTROL`, other than Saryth.
fn another_creature_or_land_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && (targets::CREATURE_OR_LAND_YOU_CONTROL.filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        effects::untap_targets,
        "{1}, {T}: Untap another target creature or land you control.",
    )
    .targets(&[target(another_creature_or_land_you_control)])],
    statics: &[
        static_ability(
            Layer::Ability,
            other_tapped_creatures_you_control,
            statics::have_deathtouch,
            "Other tapped creatures you control have deathtouch.",
        ),
        static_ability(
            Layer::Ability,
            other_untapped_creatures_you_control,
            statics::have_hexproof,
            "Other untapped creatures you control have hexproof.",
        ),
    ],
    ..oracle::SARYTH_THE_VIPERS_FANG
};
