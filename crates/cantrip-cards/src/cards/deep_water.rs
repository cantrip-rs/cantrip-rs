use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "{U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type." (CR 614.1a).
fn made_1_applies(
    q: &dyn Query,
    asker: &Asker,
    _: ObjectId,
    proposal: &Proposal,
) -> bool {
    let Proposal::ManaProduction(m) = proposal else { return false };
    let id = m.permanent;
    if (q.chars(id).is(CardType::Land) && asker.controller == q.controller(id))
        && m.player == asker.controller
    {
        return true;
    }
    false
}

/// "{U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type." (CR 614.1a).
fn made_1_apply(_: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    let Proposal::ManaProduction(m) = proposal else { return };
    let total = m.total();
    m.mana = ManaPool::default();
    m.mana.0[Mana::U as usize] = total;
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}"),
            replacements::make_replacement_this_turn,
            "{U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type.",
        ),
    ],
    granted_replacements: &[
        granted_replacement(
                ReplacementKind::ManaProduction,
                made_1_applies,
                made_1_apply,
                "{U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type.",
            )
            .text(
                "Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type.",
            ),
    ],
    ..oracle::DEEP_WATER
};
