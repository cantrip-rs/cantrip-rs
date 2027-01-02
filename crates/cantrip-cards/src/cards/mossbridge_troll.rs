use cantrip_api::pay::{Act, Does, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

/// "Tap any number of untapped creatures you control other than this creature with total power 10 or greater" (CR 601.2h, 602.2b): no
/// {T} of theirs, so one that came under your control this turn may be tapped (CR 302.6). They saddle and crew nothing (CR
/// 702.122c, 702.171c), so each counts as its own power, whatever it saddles or crews as.
static TAP_TOTAL_POWER: PayRule = PayRule {
    does: Does::new(Act::Tap, Zones::BATTLEFIELD, Zones::NONE),
    takes: |q, p| {
        let mut from = p.permanents(q);
        from.retain(|&id| id != p.asker.source && !q.obj(id).tapped && q.chars(id).is(CardType::Creature));
        Take::adding_up(from, "power", p.n, |id| q.chars(id).power.unwrap_or(0))
    },
    pay: |g, p, chosen| Ok(p.tap(g, chosen)),
    words: |_, p| format!("Tap other creatures with total power {} or greater", p.n),
    ..PayRule::NOTHING
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        part(&TAP_TOTAL_POWER, 10),
        effects::this_gets::<20, 20>,
        "Tap any number of untapped creatures you control other than this creature with total power 10 or greater: This creature gets +20/+20 until end of turn.",
    )],
    replacements: &[regenerate::THIS_IF_IT_WOULD_BE_DESTROYED],
    ..oracle::MOSSBRIDGE_TROLL
};
