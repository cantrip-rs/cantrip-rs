use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "If you would put one or more counters on a creature or planeswalker you control or on yourself" (CR 614.1a, 122.1): the counters
/// its controller puts, those with which a permanent enters included (CR 122.6a). `double_counters_applies` is "if you would put one
/// or more counters", whoever or whatever gets them; the recipient is asked here.
fn you_put_counters_on_yours_or_yourself(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::double_counters_applies(proposal, asker)
        && match proposal {
            Proposal::Counters(c) => {
                let recipient = q.chars(c.object);
                c.controller == asker.controller
                    && (c.entering || q.is_on_battlefield(c.object))
                    && (recipient.is(CardType::Creature) || recipient.is(CardType::Planeswalker))
            }
            Proposal::PlayerCounters(c) => c.player == asker.controller,
            _ => false,
        }
}

/// "... put that many plus one of each of those kinds of counters": one more of each kind put on the permanent, or of each kind the
/// player gets, and none of a kind not being put.
fn that_many_plus_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    replacements::plus_one_of_each_kind_apply(proposal);
    if let Proposal::PlayerCounters(c) = proposal {
        for n in [&mut c.poison, &mut c.energy, &mut c.experience, &mut c.rad] {
            if *n > 0 {
                *n += 1;
            }
        }
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Counters,
        you_put_counters_on_yours_or_yourself,
        that_many_plus_one,
        "put that many plus one of each of those kinds of counters on that permanent or player instead",
    )],
    ..oracle::LAEZEL_VLAAKITHS_CHAMPION
};
