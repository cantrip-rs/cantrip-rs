use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, targets};
use cantrip_oracle as oracle;

/// "Gain control of target permanent until end of turn. Untap it. It gains haste until end of turn." (CR 613.1b, 611.2a): any
/// permanent, one you already control included (the ruling).
fn catch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_untap_haste(g, item);
    Ok(())
}

pub static CATCH: CardDef = CardDef { spell: spell(&[targets::PERMANENT], catch), ..oracle::CATCH };

/// The types Release names, in the order it names them, each with the word its question uses.
const TYPES: [(CardType, &str); 5] = [
    (CardType::Artifact, "artifact"),
    (CardType::Creature, "creature"),
    (CardType::Enchantment, "enchantment"),
    (CardType::Land, "land"),
    (CardType::Planeswalker, "planeswalker"),
];

/// How many of `types` can each be given a permanent of its own among `permanents`: every set of types (a bit each) that some
/// of the permanents, one type each, can stand for, a permanent at a time.
fn most_types(q: &dyn Query, types: &[(CardType, &str)], permanents: &[ObjectId]) -> u32 {
    let mut stood_for = vec![false; 1 << types.len()];
    stood_for[0] = true;
    for &id in permanents {
        let c = q.chars(id);
        for set in (0..stood_for.len()).rev().filter(|&set| stood_for[set]).collect::<Vec<_>>() {
            for (bit, &(kind, _)) in types.iter().enumerate() {
                if c.is(kind) {
                    stood_for[set | 1 << bit] = true;
                }
            }
        }
    }
    (0..stood_for.len()).filter(|&set| stood_for[set]).map(|set| set.count_ones()).max().unwrap_or(0)
}

/// "Each player sacrifices an artifact, a creature, an enchantment, a land, and a planeswalker of their choice." Each player,
/// in turn order from the active player, chooses a permanent for each type, and then everything chosen is sacrificed at once
/// (CR 101.4, 701.21a, the ruling). A permanent is chosen for one of its types only, and a player must sacrifice as close to
/// five as possible (the ruling), so a type is offered only the permanents that leave the most types with one of their own:
/// with an artifact creature, another creature and no other artifact, the artifact creature is the artifact.
fn release(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut doomed: Vec<(PlayerId, ObjectId)> = Vec::new();
    players::each_in_turn(g, &players, |g, who| {
        let mut left: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| g.can_sacrifice(who, id)).collect();
        for (i, &(kind, word)) in TYPES.iter().enumerate() {
            let most = most_types(g, &TYPES[i..], &left);
            let without = |id: ObjectId| left.iter().copied().filter(|&other| other != id).collect::<Vec<_>>();
            let eligible: Vec<ObjectId> = left
                .iter()
                .copied()
                .filter(|&id| g.chars(id).is(kind) && 1 + most_types(g, &TYPES[i + 1..], &without(id)) == most)
                .collect();
            let chosen = if eligible.len() <= 1 {
                eligible
            } else {
                choose::select(g, who, item.object, Purpose::Sacrifice, eligible, select::cards(select::exactly(1)).called(word))?
            };
            left.retain(|id| !chosen.contains(id));
            doomed.extend(chosen.into_iter().map(|id| (who, id)));
        }
        Ok(())
    })?;
    g.sacrifice_each(&doomed);
    Ok(())
}

pub static RELEASE: CardDef = CardDef { spell: spell(&[], release), ..oracle::RELEASE };

pub static CARD: CardDef = CardDef { split: Some((&CATCH, &RELEASE)), fuse: true, ..oracle::CATCH_RELEASE };

pub static EXTRA: &[&CardDef] = &[&CATCH, &RELEASE];
