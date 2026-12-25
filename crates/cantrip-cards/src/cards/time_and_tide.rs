use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Simultaneously, all phased-out creatures phase in and all creatures with phasing phase out." (CR 702.26b-c): one event for
/// every player's, each set read before anything moves, so a creature with phasing that phases in stays in. A phased-out creature
/// is one that was a creature as it phased out (CR 702.26b).
fn creatures_phase_in_and_out(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures_in = |g: &dyn Game, zone: Zone| -> Vec<ObjectId> {
        g.state().zone(zone).iter().copied().filter(|&id| g.chars(id).is(CardType::Creature)).collect()
    };
    let coming = creatures_in(g, Zone::PHASED_OUT);
    let mut going = creatures_in(g, Zone::BATTLEFIELD);
    going.retain(|&id| g.chars(id).keywords.has(Keyword::Phasing));
    g.phase_in_and_out(&coming, &going);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], creatures_phase_in_and_out), ..oracle::TIME_AND_TIDE };
