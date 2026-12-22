//! Party (CR 700.8): a player's party is up to one Cleric, one Rogue, one Warrior and one Wizard creature they control.
//! Nobody declares the party; the game works out its size, from zero to four (CR 700.8a). A creature fills one of the roles
//! it has a type for, and no creature fills two (CR 700.8b), so a Cleric Wizard alone is a party of one, and a Cleric Wizard
//! with a Cleric is a party of two. A party of four is a full party (CR 700.8c).

use cantrip_api::*;

/// The four creature types a party has one role each for, in the order of CR 700.8.
const ROLES: [Subtype; 4] = [Subtype::Cleric, Subtype::Rogue, Subtype::Warrior, Subtype::Wizard];

/// The size of `player`'s party as the game is now (CR 700.8a): only the creatures they control, with the types they have now.
pub fn size(q: &dyn Query, player: PlayerId) -> u32 {
    size_with(q.state(), player, |id| q.chars(id))
}

/// The same size during a continuous effect, using the characteristics from the layers before it (CR 613.1): a
/// characteristic-defining ability (Archpriest of Iona's power, CR 604.3) or a later power and toughness change (Ravager's Mace's
/// +1/+0 for each) reads the controllers and types the earlier layers have made.
pub fn size_in_layers(q: &dyn LayerQuery, player: PlayerId) -> u32 {
    size_with(q.state(), player, |id| q.chars(id))
}

/// Whether `player` has a full party (CR 700.8c): a party of four.
pub fn full(q: &dyn Query, player: PlayerId) -> bool {
    size(q, player) == ROLES.len() as u32
}

/// "If you have a full party" (CR 603.4, 700.8c) as a triggered ability's intervening "if" clause, asked as it would trigger and again
/// as it resolves. Archpriest of Iona and Linvala, Shield of Sea Gate print it.
pub fn you_have_a_full_party(q: &dyn Query, asker: &Asker) -> bool {
    full(q, asker.controller)
}

fn size_with(state: &GameState, player: PlayerId, chars: impl Fn(ObjectId) -> Chars) -> u32 {
    let mut creatures: Vec<[bool; 4]> = Vec::new();
    for &id in state.battlefield() {
        if state.obj(id).controller != player {
            continue;
        }
        let c = chars(id);
        if c.is(CardType::Creature) {
            creatures.push(ROLES.map(|role| c.has_subtype(role)));
        }
    }
    max_matching(&creatures)
}

/// The largest number of creatures that can each take a different role they have (CR 700.8a, 700.8b): an augmenting-path
/// matching of creatures to the four roles. `roles[i][r]` is whether creature `i` has role `r`'s type.
fn max_matching(roles: &[[bool; 4]]) -> u32 {
    let mut owner: [Option<usize>; 4] = [None; 4];
    let mut size = 0;
    for creature in 0..roles.len() {
        let mut tried = [false; 4];
        if assign(roles, creature, &mut owner, &mut tried) {
            size += 1;
        }
    }
    size
}

/// Gives `creature` a role, moving the creature that holds one of its roles to another if that is what it takes.
fn assign(roles: &[[bool; 4]], creature: usize, owner: &mut [Option<usize>; 4], tried: &mut [bool; 4]) -> bool {
    for role in 0..4 {
        if !roles[creature][role] || tried[role] {
            continue;
        }
        tried[role] = true;
        let free = match owner[role] {
            None => true,
            Some(holder) => assign(roles, holder, owner, tried),
        };
        if free {
            owner[role] = Some(creature);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::max_matching;

    const NONE: [bool; 4] = [false; 4];
    const CLERIC: [bool; 4] = [true, false, false, false];
    const ROGUE: [bool; 4] = [false, true, false, false];
    const WARRIOR: [bool; 4] = [false, false, true, false];
    const CLERIC_WIZARD: [bool; 4] = [true, false, false, true];
    const CLERIC_ROGUE: [bool; 4] = [true, true, false, false];
    const ROGUE_WARRIOR: [bool; 4] = [false, true, true, false];
    const CHANGELING: [bool; 4] = [true; 4];

    /// Each creature counts for one role and each role counts one creature (CR 700.8, 700.8b).
    #[test]
    fn a_creature_fills_one_role_and_a_role_takes_one_creature() {
        assert_eq!(max_matching(&[]), 0);
        assert_eq!(max_matching(&[NONE, NONE]), 0);
        assert_eq!(max_matching(&[CLERIC, CLERIC, CLERIC]), 1);
        assert_eq!(max_matching(&[CHANGELING]), 1, "one creature with every type is a party of one");
        assert_eq!(max_matching(&[CHANGELING; 6]), 4, "a party is never more than four");
    }

    /// The highest number is the one counted, whatever order the creatures come in (CR 700.8b).
    #[test]
    fn creatures_with_several_types_are_counted_to_the_highest_number() {
        assert_eq!(max_matching(&[CLERIC_WIZARD, CLERIC]), 2);
        assert_eq!(max_matching(&[CLERIC, CLERIC_WIZARD]), 2);
        assert_eq!(max_matching(&[CLERIC_ROGUE, ROGUE_WARRIOR, CLERIC, ROGUE]), 3, "three roles between four creatures");
        assert_eq!(max_matching(&[CLERIC_ROGUE, ROGUE_WARRIOR, CLERIC_WIZARD, CLERIC]), 4, "each moves on to its other type");
        assert_eq!(max_matching(&[CHANGELING, WARRIOR, ROGUE, CLERIC]), 4, "the changeling is left the Wizard's place");
    }
}
