use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Black creatures": of the color the enchantment's own text names now, a changed color word included (CR 612.1).
fn is_black(q: &dyn Query, source: ObjectId, creature: ObjectId) -> bool {
    q.chars(creature).colors.has(q.words(source).color(Color::Black))
}

/// "Black creatures can't attack." (CR 508.1c): a black creature, whoever controls it, may not be declared an attacker. A creature
/// already attacking stays so if it stops being black afterwards (CR 506.4a).
fn black_creatures_cant_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    !is_black(q, asker.source, attacker)
}

/// "Black creatures can't block." (CR 509.1b): a black creature, whoever controls it, may not block.
fn black_creatures_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !is_black(q, source, blocker)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[black_creatures_cant_attack],
    block_rules: &[black_creatures_cant_block],
    ..oracle::LIGHT_OF_DAY
};
