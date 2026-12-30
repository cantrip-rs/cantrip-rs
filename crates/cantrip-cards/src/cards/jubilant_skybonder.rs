use cantrip_api::*;
use cantrip_mechanics::{
    cost_reduction::opponents_spells_cost_more_for_each_target_with,
    statics::{grant_delayed_ability, your_creatures},
};
use cantrip_oracle as oracle;

const COSTS_MORE_TO_TARGET: &str = "Spells your opponents cast that target this creature cost {2} more to cast.";

/// "Creatures you control with flying" (CR 613.1f), this creature among them while it flies.
fn your_creatures_with_flying(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.keywords.has(Keyword::Flying) && your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    // The ability given is only a mark on its creature: what it does to costs is `cost_changes`.
    delayed: &[AbilityDef::Static(StaticDef { text: COSTS_MORE_TO_TARGET, layer: Layer::End, own: true, ..StaticDef::BLANK })],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_flying,
        grant_delayed_ability,
        "Creatures you control with flying have \"Spells your opponents cast that target this creature cost {2} more to cast.\"",
    )],
    cost_changes: &[|q, source, player, costed, targets| opponents_spells_cost_more_for_each_target_with::<2>(q, source, player, costed, targets, &CARD.delayed[0])],
    ..oracle::JUBILANT_SKYBONDER
};
