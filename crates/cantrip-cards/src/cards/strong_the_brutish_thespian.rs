use cantrip_api::*;
use cantrip_mechanics::triggers::{ward, THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "you get three rad counters and put three +1/+1 counters on Strong" (CR 122.1): the player gets theirs though Strong has left
/// the battlefield (CR 113.7a); only the +1/+1 counters are lost then.
fn three_rads_and_three_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_rad(item.controller, 3);
    g.add_counters(item.object, CounterKind::PlusOne, 3);
    Ok(())
}

/// "rather than lose life from radiation": life its controller would lose as a result of the triggered ability associated with rad
/// counters (CR 729.1a), so while that ability, one of the rules' own, carries out its instructions.
fn you_lose_life_from_radiation(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::LifeChange(l) = proposal else { return false };
    l.amount < 0
        && l.player == asker.controller
        && q.instructing().is_some_and(|item| {
            item.ability.index == intrinsic::RADIATION && std::ptr::eq(q.card(item.ability.card), &intrinsic::INTRINSIC)
        })
}

/// "You gain life" instead (CR 614.1a), as much as would have been lost.
fn gain_it(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = l.amount.saturating_neg();
    }
}

/// Damage from several sources at once triggers enrage once (CR 603.2c, 510.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2}"),
        triggered(
            THIS_TAKES_DAMAGE,
            three_rads_and_three_counters,
            "Enrage \u{2014} Whenever Strong is dealt damage, you get three rad counters and put three +1/+1 counters on Strong.",
        ),
    ],
    replacements: &[replacement(ReplacementKind::LifeChange, you_lose_life_from_radiation, gain_it, "gain life rather than lose it from radiation")],
    ..oracle::STRONG_THE_BRUTISH_THESPIAN
};
