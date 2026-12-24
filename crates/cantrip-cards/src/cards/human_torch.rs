use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

const PAY_RGWU: Question = Question::new(
    "PayRGWU",
    "pay {R}{G}{W}{U}?",
    "Otherwise nothing more happens this combat",
    "Pay {R}{G}{W}{U}",
    "Don't pay",
)
.no_default();

/// "If you've cast a noncreature spell this turn" (CR 601.2i, 603.4): one the controller cast this turn, counted as cast, of any
/// spell that was not a creature. Asked as the beginning of combat step begins and again as the ability resolves.
fn you_cast_a_noncreature_spell_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().casts_by(asker.controller).any(|c| !c.is(CardType::Creature))
}

/// "Human Torch gains flying, double strike, and haste until end of turn" (CR 611.2a, 613.1f): three keywords from its own effect,
/// each for the rest of the turn, so it can attack this combat. One instruction (CR 608.2c), so the three are judged together.
fn gain_flying_double_strike_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        for keyword in [Keyword::Flying, Keyword::DoubleStrike, Keyword::Haste] {
            effects::gain_until_end_of_turn(g, item.object, item.object, keyword);
        }
        Ok(())
    })
}

/// "You may pay {R}{G}{W}{U}. If you do, until end of turn, whenever he deals combat damage to an opponent, ..." (CR 118.12, 603.7b):
/// the controller decides as the ability resolves, and paying sets up a delayed trigger for the rest of the turn. He does not gain an
/// ability, so losing his abilities does not stop it.
fn pay_rgwu_for_the_damage_trigger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{R}{G}{W}{U}"), &PAY_RGWU)? {
        delayed::this_turn(g, item, item.object);
    }
    Ok(())
}

/// "Whenever he deals combat damage to an opponent" (CR 510.2, 603.7d): an opponent of the delayed trigger's controller, whoever
/// controls him by then. The player is the subject, and the amount is carried for "that much".
fn this_deals_combat_damage_to_your_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *source == me.source && *amount > 0 && q.state().opponents(me.controller).any(|o| o == *p) =>
        {
            Some(Fired { subject: Target::Player(*p), data: [*amount, 0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            gain_flying_double_strike_and_haste,
            "At the beginning of combat on your turn, if you've cast a noncreature spell this turn, Human Torch gains flying, double strike, and haste until end of turn.",
        )
        .condition(you_cast_a_noncreature_spell_this_turn),
        triggered(
            triggers::THIS_ATTACKS,
            pay_rgwu_for_the_damage_trigger,
            "Whenever Human Torch attacks, you may pay {R}{G}{W}{U}. If you do, until end of turn, whenever he deals combat damage to an opponent, he deals that much damage to each other opponent.",
        ),
    ],
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, this_deals_combat_damage_to_your_opponent),
        effects::this_deals_that_much_damage_to_each_other_opponent,
        "Whenever he deals combat damage to an opponent, he deals that much damage to each other opponent.",
    )
    .damage_amount()],
    ..oracle::HUMAN_TORCH
};
