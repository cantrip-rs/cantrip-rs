use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever Taranika attacks, untap another target creature you control. Until end of turn, that creature has base power and
/// toughness 4/4 and gains indestructible." (CR 701.26b, 613.4b, 702.12b): the base is set in layer 7b, so counters and pumps
/// still add to it.
fn untap_and_make_it_4_4_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(creature);
    g.end_sentence();
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::SetPt(4, 4), Duration::EndOfTurn);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Indestructible);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        untap_and_make_it_4_4_indestructible,
        "Whenever Taranika attacks, untap another target creature you control. Until end of turn, that creature has base power and toughness 4/4 and gains indestructible.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::TARANIKA_AKROAN_VETERAN
};
