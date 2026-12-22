use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Put a -0/-1 counter on this creature: Add {G}. Activate only once each turn." A mana ability (CR 605.1a) whose cost is a
/// counter put on the creature (CR 118.3), so it can lower the toughness; the once-each-turn limit is a restriction on its use (CR 602.5b).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(put_counters(CounterKind::Plus0Minus1, 1), add(Mana::G), "Put a -0/-1 counter on this creature: Add {G}. Activate only once each turn.").once_each_turn()],
    ..oracle::WALL_OF_ROOTS
};
