use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

/// "If a red source you control would deal damage to a permanent or player this turn" (CR 614.1a, 611.2a): a source that is red, and
/// controlled by this effect's player, as it would deal the damage, once that damage is divided (the ruling).
fn your_red_source(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let red = q.words(asker.source).color(Color::Red);
    matches!(proposal, Proposal::Damage(d) if q.controller(d.source) == asker.controller
        && q.damage_source_chars(d.source).colors.has(red))
}

fn plus_two(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount += 2;
    }
}

const PLUS_TWO: &str = "If a red source you control would deal damage to a permanent or player this turn, it deals that much damage plus 2 to that permanent or player instead.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(
            1,
            |g, item| {
                g.discard_hand(item.controller);
                Ok(())
            },
            "I \u{2014} Discard your hand.",
        ),
        chapter(2, |g, item| effects::draw(g, item, 2), "II \u{2014} Draw two cards."),
        chapter(
            3,
            replacements::make_replacement_this_turn,
            "III \u{2014} If a red source you control would deal damage to a permanent or player this turn, it deals that much damage plus 2 to that permanent or player instead.",
        ),
    ],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, your_red_source, plus_two, "deals that much damage plus 2 instead").text(PLUS_TWO)],
    ..oracle::THE_FLAME_OF_KELD
};
