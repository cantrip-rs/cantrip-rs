use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Blue creatures you control can't be blocked" (CR 509.1b): a restriction on blocking, not an ability the creatures have;
/// the color word is read through this creature's own text (CR 612.2).
fn your_blue_creatures_cant_be_blocked(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.controller(attacker) != q.controller(source) || !q.chars(attacker).colors.has(q.words(source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef { block_rules: &[your_blue_creatures_cant_be_blocked], ..oracle::DEEPCHANNEL_MENTOR };
