use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Whenever a source you control deals damage, if at least one permanent or player was dealt exactly 2 of that damage" (CR 603.2,
/// 120.2): a source Matoc's controller controlled as it dealt the damage, itself among them, whose damage to one recipient - once
/// replaced and prevented (CR 120.4) - is 2. What it dealt cannot change afterwards, so the "if" has the same answer as the
/// ability resolves (CR 603.4). One source dealing damage to several at the same time is one trigger however many of them were
/// dealt 2; each source is its own (`batch_by_data` on the source, CR 603.2c).
fn source_you_control_deals_exactly_two(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, amount: 2, controller, .. } if *controller == me.controller => {
            Some(Fired { subject: Target::None, data: [0, source.0] })
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, source_you_control_deals_exactly_two),
            library::exile_top_card_play_until_end_of_next_turn,
            "Whenever a source you control deals damage, if at least one permanent or player was dealt exactly 2 of that damage, exile the top card of your library. You may play it until the end of your next turn.",
        )
        .once_per_batch()
        .batch_by_data(),
        ability(
            cost("{R}").and(TAP).and(exile_from_graveyard(2)),
            effects::damage_first_target::<2>,
            "{R}, {T}, Exile two cards from your graveyard: Matoc deals 2 damage to any other target.",
        )
        .targets(&[targets::ANY_OTHER_TARGET]),
    ],
    ..oracle::MATOC_LAVAMANCER
};
