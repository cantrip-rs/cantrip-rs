use cantrip_api::*;
use cantrip_mechanics::{chosen_type::your_permanent_spell_or_card, statics::artifact_too, targets::is_permanent_card};
use cantrip_oracle as oracle;

/// "Nonland permanents you control ... The same is true for permanent spells you control and nonland permanent cards you own
/// that aren't on the battlefield" (CR 110.4a, 205.1b, 611.3a, 613.1d): on the battlefield anything that is no land, and
/// anywhere else a permanent card or spell that is no land, so no instant or sorcery; whose they are is
/// `your_permanent_spell_or_card`. What is a land is asked as the layer stands, so it waits for an effect that makes lands,
/// however new that is (CR 613.8a, Ashaya, Soul of the Wild).
fn your_nonland_permanents_spells_and_cards(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !so_far.is(CardType::Land)
        && (q.state().obj(affected).zone.is(ZoneKind::Battlefield) || is_permanent_card(so_far))
        && your_permanent_spell_or_card(q, source, affected)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Type,
        your_nonland_permanents_spells_and_cards,
        artifact_too,
        "Nonland permanents you control are artifacts in addition to their other types. The same is true for permanent spells you control and nonland permanent cards you own that aren't on the battlefield.",
    )
    .everywhere()],
    ..oracle::ENCROACHING_MYCOSYNTH
};
