use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

/// "If it wasn't blocking" (CR 603.10a, 509.1g): whether it was a blocking creature as it left the battlefield. It still was one
/// when the attacker it blocked had left combat first, so that is asked of it and not of what it blocked.
fn wasnt_blocking(q: &dyn Query, asker: &Asker) -> bool {
    !q.was_blocking(asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, |g, item| effects::draw(g, item, 1), "When this creature dies, if it wasn't blocking, draw a card.").condition(wasnt_blocking)],
    ..oracle::GUILDSWORN_PROWLER
};
