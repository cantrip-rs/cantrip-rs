use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you control a Basri planeswalker" (CR 603.4, 205.3j): a planeswalker you control with the Basri planeswalker type, Basri Ket
/// among them. Judged as the beginning of combat comes and again as the ability resolves (CR 603.4), so a Basri that leaves in between
/// stops the counter. An opponent's Basri does not count, since the words say "you control".
fn you_control_a_basri_planeswalker(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let c = q.chars(id);
        c.is(CardType::Planeswalker) && c.has_subtype(Subtype::Basri)
    })
}

/// "At the beginning of combat on your turn, if you control a Basri planeswalker, put a +1/+1 counter on this creature." (CR 603.2,
/// 122.1): the ability's own permanent gets the counter; on a turn with no Basri on your side the ability does nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::plus_one_counter_on_this,
        "At the beginning of combat on your turn, if you control a Basri planeswalker, put a +1/+1 counter on this creature.",
    )
    .condition(you_control_a_basri_planeswalker)],
    ..oracle::ADHERENT_OF_HOPE
};
