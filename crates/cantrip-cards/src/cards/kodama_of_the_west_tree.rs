use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::modified::is_modified_in_layers;
use cantrip_mechanics::statics::{have_trample, your_creatures};
use cantrip_mechanics::triggers::modified_creature_you_control_deals_combat_damage_to_player;
use cantrip_oracle as oracle;

/// "Modified creatures you control have trample" (CR 700.9, 613.1f, 702.19): each creature its controller controls that is
/// modified as the earlier layers left it, re-asked on every pass, so trample comes and goes with the modifications.
fn modified_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    your_creatures(q, source, affected, so_far) && is_modified_in_layers(q, affected)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, modified_creature_you_control_deals_combat_damage_to_player),
        |g, item| lands::search_basic_land_to_battlefield(g, item.controller, item.object, true),
        "Whenever a modified creature you control deals combat damage to a player, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        modified_creatures_you_control,
        have_trample,
        "Modified creatures you control have trample. (Equipment, Auras you control, and counters are modifications.)",
    )],
    ..oracle::KODAMA_OF_THE_WEST_TREE
};
