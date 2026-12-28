use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, tokens};
use cantrip_oracle as oracle;

/// "Prevent that damage, remove that many +1/+1 counters from Sekki, and create that many 1/1 colorless Spirit creature tokens." (CR
/// 615.5): as many tokens as the damage, however many counters there were to remove (the ruling), and all of it though the damage can't be
/// prevented (CR 615.12).
fn remove_counters_and_make_spirits(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let mut all = prevention::remove_that_many_plus_one_counters_from_this(g, asker, damage);
    all.push(Together::CreateTokens { token: &tokens::SPIRIT_1_1_COLORLESS, player: asker.controller, count: prevention::that_much(damage) });
    all
}

/// "Eight Spirits": any permanents with that subtype (the ruling), the word read through the source's text (CR 612.2).
fn a_spirit(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Spirit))
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<8>),
    preventions: &[PreventionDef {
        hint: "prevents the damage, removes that many +1/+1 counters, and creates that many Spirits",
        applies: prevention::damage_to_this,
        amount: PreventionAmount::All,
        then: Some(remove_counters_and_make_spirits),
    }],
    abilities: &[ability(
        sacrifice(8, a_spirit),
        effects::return_this_card_to_battlefield,
        "Sacrifice eight Spirits: Return this card from your graveyard to the battlefield.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::SEKKI_SEASONS_GUIDE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
