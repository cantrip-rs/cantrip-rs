use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// "Enchanted creature ... has flying, first strike, vigilance, trample, and lifelink" (CR 613.1f).
fn have_the_five_keywords(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_flying_and_first_strike(q, source, chars);
    statics::have_trample_and_lifelink(q, source, chars);
    chars.keywords = chars.keywords.with(Keyword::Vigilance);
}

/// Bestow {2}{W}{U}{B}{R}{G} (CR 702.103): as an Aura, the enchanted creature gets +4/+4 (CR 613.4c) and the five keywords. The
/// card's own five are core keywords.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::CHROMANTICORE);

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            attach::attached_object,
            have_the_five_keywords,
            "Enchanted creature has flying, first strike, vigilance, trample, and lifelink.",
        ),
        static_ability(
            Layer::PtModify,
            attach::attached_object,
            statics::plus_pt::<4, 4>,
            "Enchanted creature gets +4/+4.",
        ),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{2}{W}{U}{B}{R}{G}"),
    ..oracle::CHROMANTICORE
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
