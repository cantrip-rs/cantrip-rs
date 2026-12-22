use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target Merfolk creature gets +1/+1 and gains islandwalk until end of turn." (CR 611.2a, 702.14): the land type of the landwalk is a
/// word of this card's text (CR 612.2).
fn target_gets_and_gains_islandwalk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(walk) = Keyword::landwalk(g.words(item.object).subtype(Subtype::Island)) else { return Ok(()) };
    effects::target_creature_gets_and_gains(g, item, 1, 1, walk)
}

/// "Target land becomes an Island until end of turn." (CR 305.7, 611.2a): it loses its other land types and the abilities of its rules
/// text, and has "{T}: Add {U}".
fn target_land_becomes_an_island(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let island = g.words(item.object).subtype(Subtype::Island);
    g.add_effect(item.object, land, EffectKind::SetLandType(island), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, target_gets_and_gains_islandwalk, "{T}: Target Merfolk creature gets +1/+1 and gains islandwalk until end of turn. (It can't be blocked as long as defending player controls an Island.)")
            .targets(&[target(targets::creature_of_subtype::<{ lands::sub(Subtype::Merfolk) }>)]),
        ability(TAP, target_land_becomes_an_island, "{T}: Target land becomes an Island until end of turn.").targets(&[targets::LAND]),
    ],
    ..oracle::STREAMBED_AQUITECTS
};
