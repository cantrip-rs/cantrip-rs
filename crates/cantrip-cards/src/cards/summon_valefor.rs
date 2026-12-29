use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, targets};
use cantrip_oracle as oracle;

/// I: "Each opponent chooses a creature with the greatest mana value among creatures they control. Return those creatures to
/// their owners' hands." (CR 101.4, 202.3): the opponents choose in turn order from the active player, among the creatures
/// tied for greatest, and the chosen ones are returned together.
fn sonic_wings(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, who| {
        let creatures: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
        let greatest = creatures.iter().map(|&id| g.mana_value(id)).max();
        let mut eligible: Vec<ObjectId> = creatures.into_iter().filter(|&id| Some(g.mana_value(id)) == greatest).collect();
        if eligible.len() > 1 {
            eligible = choose::select(g, who, item.object, Purpose::ReturnToHand, eligible, select::cards(select::exactly(1)))?;
        }
        chosen.extend(eligible);
        Ok(())
    })?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, sonic_wings, "I \u{2014} Sonic Wings \u{2014} Each opponent chooses a creature with the greatest mana value among creatures they control. Return those creatures to their owners' hands."),
        chapter(2, effects::tap_and_stun::<1>, "II \u{2014} Tap up to one target creature and put a stun counter on it.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(3, effects::tap_and_stun::<1>, "III \u{2014} Tap up to one target creature and put a stun counter on it.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(4, effects::tap_and_stun::<1>, "IV \u{2014} Tap up to one target creature and put a stun counter on it.")
            .targets(&[targets::CREATURE.optional()]),
    ],
    ..oracle::SUMMON_VALEFOR
};
