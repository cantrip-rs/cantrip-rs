use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "As long as you have the city's blessing, Detectives you control can't be blocked" (CR 702.131c, 509.1b): a rule about them as
/// blockers are declared, this creature among them, not an ability they have.
fn detectives_cant_be_blocked(q: &dyn Query, source: ObjectId, _blocker: ObjectId, attacker: ObjectId) -> bool {
    let you = q.controller(source);
    !(q.state().player(you).citys_blessing
        && q.controller(attacker) == you
        && q.chars(attacker).has_subtype(q.words(source).subtype(Subtype::Detective)))
}

pub static CARD: CardDef = CardDef {
    ascend: true,
    block_rules: &[detectives_cant_be_blocked],
    abilities: &[triggered(
        triggers::YOU_DRAW_YOUR_SECOND_CARD,
        tokens::create_a_white_blue_detective,
        "Whenever you draw your second card each turn, create a 2/2 white and blue Detective creature token.",
    )],
    ..oracle::DETECTIVE_OF_THE_MONTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_BLUE_DETECTIVE];
