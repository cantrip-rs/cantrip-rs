use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics};
use cantrip_oracle as oracle;

/// The bonus this creature gives itself: it is a Sliver creature, and its controller controls a Swamp.
fn itself_as_a_sliver_creature_with_a_swamp(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::itself_while_you_control_a::<{ lands::sub(Subtype::Swamp) }>(q, source, affected, so_far)
        && statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>(q, source, affected, so_far)
}

/// Each Sliver has the quoted abilities as its own (CR 613.1f, layer 6), so "you" is that Sliver's controller (CR 109.5) and a
/// Sliver that loses its abilities loses the bonus, which applies in layer 7c (CR 613.4c).
///
/// The layers do not apply a layer 7 static ability that a permanent's own static ability gives to itself (`collect_entries`
/// takes such an ability as given by nothing), so the last static ability here is the bonus this creature gives itself. It is
/// there exactly while the first one is, and must go when the layers apply the ability themselves.
pub static CARD: CardDef = CardDef {
    delayed: &[
        granted_static_ability(
            Layer::PtModify,
            statics::itself_while_you_control_a::<{ lands::sub(Subtype::Swamp) }>,
            statics::plus_pt::<1, 1>,
            "This creature gets +1/+1 as long as you control a Swamp.",
        ),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this permanent."),
    ],
    statics: &[
        static_ability(
            Layer::Ability,
            statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::has_delayed_ability::<0>,
            "All Sliver creatures have \"This creature gets +1/+1 as long as you control a Swamp.\"",
        ),
        static_ability(
            Layer::Ability,
            statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
            statics::has_delayed_ability::<1>,
            "All Slivers have \"{B}: Regenerate this permanent.\"",
        ),
        static_ability(
            Layer::PtModify,
            itself_as_a_sliver_creature_with_a_swamp,
            statics::plus_pt::<1, 1>,
            "This creature gets +1/+1 as long as you control a Swamp.",
        ),
    ],
    ..oracle::SEDGE_SLIVER
};
