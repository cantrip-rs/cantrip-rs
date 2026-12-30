use cantrip_api::*;
use cantrip_oracle as oracle;

/// "No more than two creatures can attack you each combat." (CR 508.1c): the attacked player's cap, "you" alone; your
/// planeswalkers and other players take any number (the official ruling).
fn two_attackers_attack_you(q: &dyn Query, asker: &Asker, target: Target) -> Option<u32> {
    let Target::Player(player) = target else { return None };
    (player == q.controller(asker.source)).then_some(2)
}

pub static CARD: CardDef = CardDef { attack_limits: &[two_attackers_attack_you], ..oracle::CRAWLSPACE };
