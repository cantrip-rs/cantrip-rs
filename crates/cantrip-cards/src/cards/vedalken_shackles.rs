use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Target creature with power less than or equal to the number of Islands you control" (CR 115.1), judged as the ability is
/// activated and again as it resolves (CR 608.2b), against the Islands its controller then controls.
fn power_at_most_your_islands(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    match t {
        Target::Object(id) => {
            targets::permanent(q, id)
                && q.chars(id).is(CardType::Creature)
                && q.chars(id).power.unwrap_or(0) <= permanents_with_subtype_you_control(q, asker.controller, q.words(asker.source).subtype(Subtype::Island)) as i32
        }
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    // "You may choose not to untap this artifact during your untap step." (CR 502.3)
    may_not_untap: true,
    abilities: &[ability(
        cost("{2}, {T}"),
        effects::gain_control_of_target_while_source_tapped,
        "{2}, {T}: Gain control of target creature with power less than or equal to the number of Islands you control for as long as this artifact remains tapped.",
    )
    .targets(&[target(power_at_most_your_islands)])],
    ..oracle::VEDALKEN_SHACKLES
};
