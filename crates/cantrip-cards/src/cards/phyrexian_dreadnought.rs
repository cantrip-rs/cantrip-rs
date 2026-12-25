use cantrip_api::pay::{Act, Does, PayRule, Take, Zones};
use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Sacrifice any number of creatures with total power 12 or greater" (CR 118.12, 701.21a), this one among them if its controller
/// likes. A creature with negative power takes from the total (CR 107.1b). It is offered only where 12 can be reached (CR 118.3).
static CREATURES_WITH_TOTAL_POWER: PayRule = PayRule {
    does: Does::new(Act::Remove, Zones::BATTLEFIELD, Zones::GRAVEYARD),
    takes: |q, p| Take::adding_up(pay::chosen::permanents(q, p), "power", p.n, |id| q.chars(id).power.unwrap_or(0)),
    pay: |g, p, chosen| Ok(g.pay_with_permanents(p.payer(), PermanentAction::Sacrifice, chosen, None).then(|| chosen.to_vec())),
    words: |_, p| format!("Sacrifice any number of creatures with total power {} or greater", p.n),
    ..PayRule::NOTHING
};

const TWELVE_POWER: Cost = Cost { parts: pay::PayParts::one_filtered(&CREATURES_WITH_TOTAL_POWER, 12, targets::filters::creature), ..Cost::NONE };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        |g, item| effects::sacrifice_this_unless_pay(g, item, TWELVE_POWER),
        "When this creature enters, sacrifice it unless you sacrifice any number of creatures with total power 12 or greater.",
    )],
    ..oracle::PHYREXIAN_DREADNOUGHT
};
