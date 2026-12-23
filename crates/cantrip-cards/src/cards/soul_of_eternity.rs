use cantrip_api::*;
use cantrip_mechanics::encore;
use cantrip_oracle as oracle;

/// "Soul of Eternity's power and toughness are each equal to your life total" (CR 604.3, 613.4a): a characteristic-defining ability,
/// so it applies in every zone and to copies; it reads the life total of the player who controls the object it is on.
fn power_and_toughness_are_your_life_total(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let life = q.state().player(q.controller(source)).life;
    chars.power = Some(life);
    chars.toughness = Some(life);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_your_life_total,
        "Soul of Eternity's power and toughness are each equal to your life total.",
    )
    .lost_pt(0, 0)],
    abilities: &[encore::ability(
        mana("{7}{W}{W}"),
        "Encore {7}{W}{W} ({7}{W}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
    )],
    delayed: &[encore::SACRIFICE],
    ..oracle::SOUL_OF_ETERNITY
};
