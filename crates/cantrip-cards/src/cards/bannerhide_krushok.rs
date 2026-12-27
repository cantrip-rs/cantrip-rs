use cantrip_api::*;
use cantrip_mechanics::{reinforce, scavenge};
use cantrip_oracle as oracle;

/// "Reinforce 2—{1}{G} ({1}{G}, Discard this card: Put two +1/+1 counters on target creature.)" (CR 702.77a), and "Scavenge
/// {5}{G}{G}" (CR 702.97a), which exiles the card from the graveyard for its power in counters. Trample is in the JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[
        reinforce::ability::<2>(
            mana("{1}{G}"),
            "Reinforce 2\u{2014}{1}{G} ({1}{G}, Discard this card: Put two +1/+1 counters on target creature.)",
        ),
        scavenge::ability(
            mana("{5}{G}{G}"),
            "Scavenge {5}{G}{G} ({5}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)",
        ),
    ],
    ..oracle::BANNERHIDE_KRUSHOK
};
