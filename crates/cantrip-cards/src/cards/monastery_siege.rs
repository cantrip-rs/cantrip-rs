use cantrip_api::*;
use cantrip_mechanics::{choose, effects, triggers};
use cantrip_oracle as oracle;

const KHANS: u8 = 0;
const DRAGONS: u8 = 1;

/// "As this enchantment enters, choose Khans or Dragons" (CR 614.12a, 607.2f).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Khans \u{2014} At the beginning of your draw step" (CR 504.2, 603.2): after the turn's own draw, only while Khans was chosen.
fn khans_your_draw_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(KHANS)).then(|| triggers::your_draw_step(q, me, event)).flatten()
}

/// "• Dragons \u{2014} Spells your opponents cast that target you or a permanent you control cost {2} more to cast" (CR 601.2f): {2}
/// once, however many of its targets are you or yours (ruling 2014-11-24), only while Dragons was chosen.
fn dragons_tax(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    let you = q.controller(source);
    let asker = q.rule_asker(source, you, &CARD, RuleList::CostChanges, 0);
    let yours = |target: &Target| match *target {
        Target::Player(player) => player == you,
        Target::Object(id) => q.is_on_battlefield(id) && q.controller(id) == you,
        _ => false,
    };
    if q.state().opponents(you).any(|p| p == player) && targets.iter().any(yours) && choose::chosen_option(q, &asker, &CARD) == Some(DRAGONS) {
        CostDelta::more(2)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Khans", "Dragons"],
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, khans_your_draw_step),
        effects::loot,
        "Khans \u{2014} At the beginning of your draw step, draw an additional card, then discard a card.",
    )],
    cost_changes: &[dragons_tax],
    ..oracle::MONASTERY_SIEGE
};
