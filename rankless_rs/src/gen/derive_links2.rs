use dmove::{
    Entity, Link, MappableEntity, MarkedAttribute, NamespacedEntity, VariableSizeAttribute,
};

pub struct SubfieldWorks {}

pub struct CountriesTopAffCountries {}

pub struct AuthorsYearCentroid {}

pub struct SubfieldsTopCitingTopics {}

pub struct SubfieldsExpectedTotal {}

pub struct SubfieldsCitSubfields {}

pub struct SourcesTopPaperAuthors {}

pub struct YearsWorldCitations {}

pub struct SourcesRefSubfields {}

pub struct SourcesTimeline {}

pub struct SubfieldsTimeline {}

pub struct InstitutionsTopPaperAuthors {}

pub struct InstitutionsSharedCreditImpactTotal {}

pub struct TopicsCitationsYearly {}

pub struct TopicsRefSubfields {}

pub struct InstitutionsRelInsts {}

pub struct WorkCountries {}

pub struct InstitutionsRefSubfields {}

pub struct InstitutionsCitSubfields {}

pub struct CountriesTopPaperSubfields {}

pub struct InstitutionsCitationsYearly {}

pub struct CountriesTimeline {}

pub struct AuthorsSharedCreditImpactEra {}

pub struct YearsExpectedCitations {}

pub struct SourcesTopPaperTopics {}

pub struct CountriesCiteCount {}

pub struct CountriesRefSubfields {}

pub struct SubfieldsPapersYearly {}

pub struct InstitutionsTopPaperSubfields {}

pub struct InstitutionsTopCitingSubfields {}

pub struct AuthorsCitSubfields {}

pub struct SubfieldsExpectedEra {}

pub struct CountriesRelInsts {}

pub struct CountriesSharedCreditImpactTotal {}

pub struct InstitutionsExpectedTotal {}

pub struct SourcesTopJournals {}

pub struct InstitutionsTopAffCountries {}

pub struct AuthorsPapersYearly {}

pub struct CountriesTopCitingTopics {}

pub struct SubfieldPairsByPath {}

pub struct TopicsTopPaperTopics {}

pub struct CountriesSharedCreditImpactEra {}

pub struct InstitutionsTopJournals {}

pub struct SourcesCiteCount {}

pub struct TopicsTopCitingSubfields {}

pub struct InstitutionsTopCitingTopics {}

pub struct CountriesTopJournals {}

pub struct SubfieldsRelInsts {}

pub struct TopicsTopJournals {}

pub struct WorksCreditEarners {}

pub struct SourcesCitSubfields {}

pub struct TopicsCitSubfields {}

pub struct InstitutionsExpectedEra {}

pub struct AuthorsTopJournals {}

pub struct AuthorsExpectedTotal {}

pub struct SourcesRelInsts {}

pub struct SubfieldsCiteCount {}

pub struct TopicsExpectedEra {}

pub struct CountriesExpectedEra {}

pub struct AuthorsTopCitingTopics {}

pub struct AuthorsSharedCreditImpactTotal {}

pub struct AuthorWorks {}

pub struct AuthorsTopPaperTopics {}

pub struct SourceStats {}

pub struct WorkCitingCounts {}

pub struct SubfieldsTopPaperSubfields {}

pub struct WorkTopSource {}

pub struct TopicsExpectedTotal {}

pub struct CountriesTopPaperAuthors {}

pub struct CountriesTopCitingSubfields {}

pub struct AuthorsRelInsts {}

pub struct CountriesExpectedTotal {}

pub struct CountriesFieldTimeline {}

pub struct InstitutionsPapersYearly {}

pub struct SourcesPapersYearly {}

pub struct CountriesCitSubfields {}

pub struct InstitutionsTopPaperTopics {}

pub struct AuthorsTopAffCountries {}

pub struct CountriesPapersYearly {}

pub struct SourcesTopCitingTopics {}

pub struct SubfieldsTopCitingSubfields {}

pub struct CountryWorks {}

pub struct SourcesCitationsYearly {}

pub struct SubfieldsRefSubfields {}

pub struct SourcePairsByPath {}

pub struct TopicsTopPaperAuthors {}

pub struct InstitutionsTimeline {}

pub struct InstitutionsCiteCount {}

pub struct CountriesCitationsYearly {}

pub struct SourcesTopAffCountries {}

pub struct TopicsTopAffCountries {}

pub struct AuthorsTopCitingSubfields {}

pub struct InstitutionWorks {}

pub struct AuthorsRefSubfields {}

pub struct TopicsTopPaperSubfields {}

pub struct AuthorsCitationsYearly {}

pub struct AuthorsTopPaperSubfields {}

pub struct SubfieldsTopAffCountries {}

pub struct AuthorsExpectedEra {}

pub struct SubfieldsTopJournals {}

pub struct SourcesExpectedTotal {}

pub struct AuthorsCiteCount {}

pub struct TopicsPapersYearly {}

pub struct SubfieldsTopPaperAuthors {}

pub struct TopicsTopCitingTopics {}

pub struct SourcesTopPaperSubfields {}

pub struct SourcesTopCitingSubfields {}

pub struct QsCiteCount {}

pub struct AuthorsTopPaperAuthors {}

pub struct TopicsCiteCount {}

pub struct SubfieldsTopPaperTopics {}

pub struct InstitutionsSharedCreditImpactEra {}

pub struct CountriesTopPaperTopics {}

pub struct TopicsRelInsts {}

pub struct SourcesExpectedEra {}

pub struct SubfieldsCitingShare {}

pub struct SubfieldsCitationsYearly {}

impl Entity for YearsExpectedCitations {
    type T = [f32; 77];
    const N: usize = 19558;
    const NAME: &str = "years-expected-citations";
}

impl MappableEntity for YearsExpectedCitations {
    type KeyType = usize;
}

impl NamespacedEntity for YearsExpectedCitations {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTableMarker>
    for crate::steps::a1_entity_mapping::Years
{
    type AttributeEntity = YearsExpectedCitations;
}

impl Entity for SubfieldsCitingShare {
    type T = f32;
    const N: usize = 253;
    const NAME: &str = "subfields-citing-share";
}

impl MappableEntity for SubfieldsCitingShare {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsCitingShare {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitingShareMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsCitingShare;
}

impl Entity for YearsWorldCitations {
    type T = [u32; 77];
    const N: usize = 1;
    const NAME: &str = "years-world-citations";
}

impl MappableEntity for YearsWorldCitations {
    type KeyType = usize;
}

impl NamespacedEntity for YearsWorldCitations {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::WorldCitationsMarker>
    for crate::steps::a1_entity_mapping::Years
{
    type AttributeEntity = YearsWorldCitations;
}

impl Entity for WorksCreditEarners {
    type T = crate::steps::derive_links2::WorkCreditEarners;
    const N: usize = 98330459;
    const NAME: &str = "works-credit-earners";
}

impl MappableEntity for WorksCreditEarners {
    type KeyType = usize;
}

impl NamespacedEntity for WorksCreditEarners {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CreditEarnersMarker> for crate::gen::a1_entity_mapping::Works {
    type AttributeEntity = WorksCreditEarners;
}

impl Entity for CountryWorks {
    type T = Box<[u32]>;
    const N: usize = 234;
    const NAME: &str = "country-works";
}

impl MappableEntity for CountryWorks {
    type KeyType = usize;
}

impl VariableSizeAttribute for CountryWorks {
    type SizeType = u32;
    type LocType = u32;
}

impl NamespacedEntity for CountryWorks {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::MainWorkMarker> for crate::gen::a1_entity_mapping::Countries {
    type AttributeEntity = CountryWorks;
}

impl Entity for SourcesCiteCount {
    type T = u32;
    const N: usize = 46572;
    const NAME: &str = "sources-cite-count";
}

impl MappableEntity for SourcesCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesCiteCount;
}

impl Entity for SourcesCitSubfields {
    type T = [u32; 253];
    const N: usize = 46572;
    const NAME: &str = "sources-cit-subfields";
}

impl MappableEntity for SourcesCitSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesCitSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesCitSubfields;
}

impl Entity for SourcesRefSubfields {
    type T = [u32; 253];
    const N: usize = 46572;
    const NAME: &str = "sources-ref-subfields";
}

impl MappableEntity for SourcesRefSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesRefSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::RefSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesRefSubfields;
}

impl Entity for SourcesTopPaperSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 46572;
    const NAME: &str = "sources-top-paper-subfields";
}

impl MappableEntity for SourcesTopPaperSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopPaperSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperSfMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesTopPaperSubfields;
}

impl Entity for SourcesTopCitingSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 46572;
    const NAME: &str = "sources-top-citing-subfields";
}

impl MappableEntity for SourcesTopCitingSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopCitingSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingSfMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesTopCitingSubfields;
}

impl Entity for SourcesTopPaperTopics {
    type T = [(u32, u16); 8];
    const N: usize = 46572;
    const NAME: &str = "sources-top-paper-topics";
}

impl MappableEntity for SourcesTopPaperTopics {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopPaperTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperTopicMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesTopPaperTopics;
}

impl Entity for SourcesTopCitingTopics {
    type T = [(u32, u16); 8];
    const N: usize = 46572;
    const NAME: &str = "sources-top-citing-topics";
}

impl MappableEntity for SourcesTopCitingTopics {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopCitingTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingTopicMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesTopCitingTopics;
}

impl Entity for SourcesTopPaperAuthors {
    type T = [(u32, u32); 25];
    const N: usize = 46572;
    const NAME: &str = "sources-top-paper-authors";
}

impl MappableEntity for SourcesTopPaperAuthors {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopPaperAuthors {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top15AuthorMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesTopPaperAuthors;
}

impl Entity for SourcesTopJournals {
    type T = [(u32, u16); 5];
    const N: usize = 46572;
    const NAME: &str = "sources-top-journals";
}

impl MappableEntity for SourcesTopJournals {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopJournals {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopJournalMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesTopJournals;
}

impl Entity for SourcesTopAffCountries {
    type T = [(u32, u8); 3];
    const N: usize = 46572;
    const NAME: &str = "sources-top-aff-countries";
}

impl MappableEntity for SourcesTopAffCountries {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTopAffCountries {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top3AffCountryMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesTopAffCountries;
}

impl Entity for SourcesRelInsts {
    type T = [crate::steps::derive_links2::InstRelation; 8];
    const N: usize = 46572;
    const NAME: &str = "sources-rel-insts";
}

impl MappableEntity for SourcesRelInsts {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesRelInsts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::InstRelMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesRelInsts;
}

impl Entity for SourcesPapersYearly {
    type T = [u32; 11];
    const N: usize = 46572;
    const NAME: &str = "sources-papers-yearly";
}

impl MappableEntity for SourcesPapersYearly {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesPapersYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyPapersMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesPapersYearly;
}

impl Entity for SourcesCitationsYearly {
    type T = [u32; 11];
    const N: usize = 46572;
    const NAME: &str = "sources-citations-yearly";
}

impl MappableEntity for SourcesCitationsYearly {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesCitationsYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyCitationsMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesCitationsYearly;
}

impl Entity for SourcesExpectedEra {
    type T = [f32; 11];
    const N: usize = 46572;
    const NAME: &str = "sources-expected-era";
}

impl MappableEntity for SourcesExpectedEra {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesExpectedEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedEraMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesExpectedEra;
}

impl Entity for SourcesExpectedTotal {
    type T = f32;
    const N: usize = 46572;
    const NAME: &str = "sources-expected-total";
}

impl MappableEntity for SourcesExpectedTotal {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesExpectedTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTotalMarker>
    for crate::gen::a1_entity_mapping::Sources
{
    type AttributeEntity = SourcesExpectedTotal;
}

impl Entity for SourcesTimeline {
    type T = crate::timeline::TimelineRec;
    const N: usize = 46572;
    const NAME: &str = "sources-timeline";
}

impl MappableEntity for SourcesTimeline {
    type KeyType = usize;
}

impl NamespacedEntity for SourcesTimeline {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TimelineMarker> for crate::gen::a1_entity_mapping::Sources {
    type AttributeEntity = SourcesTimeline;
}

impl Entity for SourceStats {
    type T = (u32, u8);
    const N: usize = 46572;
    const NAME: &str = "source-stats";
}

impl MappableEntity for SourceStats {
    type KeyType = usize;
}

impl NamespacedEntity for SourceStats {
    const NS: &str = "derive_links2";
}

impl Entity for QsCiteCount {
    type T = u32;
    const N: usize = 6;
    const NAME: &str = "qs-cite-count";
}

impl MappableEntity for QsCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for QsCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::steps::a1_entity_mapping::Qs {
    type AttributeEntity = QsCiteCount;
}

impl Entity for CountriesCiteCount {
    type T = u32;
    const N: usize = 234;
    const NAME: &str = "countries-cite-count";
}

impl MappableEntity for CountriesCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::gen::a1_entity_mapping::Countries {
    type AttributeEntity = CountriesCiteCount;
}

impl Entity for CountriesCitSubfields {
    type T = [u32; 253];
    const N: usize = 234;
    const NAME: &str = "countries-cit-subfields";
}

impl MappableEntity for CountriesCitSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesCitSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesCitSubfields;
}

impl Entity for CountriesRefSubfields {
    type T = [u32; 253];
    const N: usize = 234;
    const NAME: &str = "countries-ref-subfields";
}

impl MappableEntity for CountriesRefSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesRefSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::RefSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesRefSubfields;
}

impl Entity for CountriesTopPaperSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 234;
    const NAME: &str = "countries-top-paper-subfields";
}

impl MappableEntity for CountriesTopPaperSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopPaperSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperSfMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesTopPaperSubfields;
}

impl Entity for CountriesTopCitingSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 234;
    const NAME: &str = "countries-top-citing-subfields";
}

impl MappableEntity for CountriesTopCitingSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopCitingSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingSfMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesTopCitingSubfields;
}

impl Entity for CountriesTopPaperTopics {
    type T = [(u32, u16); 8];
    const N: usize = 234;
    const NAME: &str = "countries-top-paper-topics";
}

impl MappableEntity for CountriesTopPaperTopics {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopPaperTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperTopicMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesTopPaperTopics;
}

impl Entity for CountriesTopCitingTopics {
    type T = [(u32, u16); 8];
    const N: usize = 234;
    const NAME: &str = "countries-top-citing-topics";
}

impl MappableEntity for CountriesTopCitingTopics {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopCitingTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingTopicMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesTopCitingTopics;
}

impl Entity for CountriesTopPaperAuthors {
    type T = [(u32, u32); 25];
    const N: usize = 234;
    const NAME: &str = "countries-top-paper-authors";
}

impl MappableEntity for CountriesTopPaperAuthors {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopPaperAuthors {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top15AuthorMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesTopPaperAuthors;
}

impl Entity for CountriesTopJournals {
    type T = [(u32, u16); 5];
    const N: usize = 234;
    const NAME: &str = "countries-top-journals";
}

impl MappableEntity for CountriesTopJournals {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopJournals {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopJournalMarker> for crate::gen::a1_entity_mapping::Countries {
    type AttributeEntity = CountriesTopJournals;
}

impl Entity for CountriesTopAffCountries {
    type T = [(u32, u8); 3];
    const N: usize = 234;
    const NAME: &str = "countries-top-aff-countries";
}

impl MappableEntity for CountriesTopAffCountries {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTopAffCountries {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top3AffCountryMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesTopAffCountries;
}

impl Entity for CountriesRelInsts {
    type T = [crate::steps::derive_links2::InstRelation; 8];
    const N: usize = 234;
    const NAME: &str = "countries-rel-insts";
}

impl MappableEntity for CountriesRelInsts {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesRelInsts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::InstRelMarker> for crate::gen::a1_entity_mapping::Countries {
    type AttributeEntity = CountriesRelInsts;
}

impl Entity for CountriesPapersYearly {
    type T = [u32; 11];
    const N: usize = 234;
    const NAME: &str = "countries-papers-yearly";
}

impl MappableEntity for CountriesPapersYearly {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesPapersYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyPapersMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesPapersYearly;
}

impl Entity for CountriesCitationsYearly {
    type T = [u32; 11];
    const N: usize = 234;
    const NAME: &str = "countries-citations-yearly";
}

impl MappableEntity for CountriesCitationsYearly {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesCitationsYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyCitationsMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesCitationsYearly;
}

impl Entity for CountriesExpectedEra {
    type T = [f32; 11];
    const N: usize = 234;
    const NAME: &str = "countries-expected-era";
}

impl MappableEntity for CountriesExpectedEra {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesExpectedEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedEraMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesExpectedEra;
}

impl Entity for CountriesExpectedTotal {
    type T = f32;
    const N: usize = 234;
    const NAME: &str = "countries-expected-total";
}

impl MappableEntity for CountriesExpectedTotal {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesExpectedTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTotalMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesExpectedTotal;
}

impl Entity for CountriesSharedCreditImpactEra {
    type T = crate::steps::derive_links2::SharedCreditImpactEra;
    const N: usize = 234;
    const NAME: &str = "countries-shared-credit-impact-era";
}

impl MappableEntity for CountriesSharedCreditImpactEra {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesSharedCreditImpactEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::SharedCreditImpactEraMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesSharedCreditImpactEra;
}

impl Entity for CountriesSharedCreditImpactTotal {
    type T = crate::steps::derive_links2::SharedCreditImpactTotal;
    const N: usize = 234;
    const NAME: &str = "countries-shared-credit-impact-total";
}

impl MappableEntity for CountriesSharedCreditImpactTotal {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesSharedCreditImpactTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::SharedCreditImpactTotalMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesSharedCreditImpactTotal;
}

impl Entity for CountriesTimeline {
    type T = crate::timeline::TimelineRec;
    const N: usize = 234;
    const NAME: &str = "countries-timeline";
}

impl MappableEntity for CountriesTimeline {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesTimeline {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TimelineMarker> for crate::gen::a1_entity_mapping::Countries {
    type AttributeEntity = CountriesTimeline;
}

impl Entity for CountriesFieldTimeline {
    type T = [u32; 77];
    const N: usize = 59202;
    const NAME: &str = "countries-field-timeline";
}

impl MappableEntity for CountriesFieldTimeline {
    type KeyType = usize;
}

impl NamespacedEntity for CountriesFieldTimeline {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::FieldTimelineMarker>
    for crate::gen::a1_entity_mapping::Countries
{
    type AttributeEntity = CountriesFieldTimeline;
}

impl Entity for SubfieldsCiteCount {
    type T = u32;
    const N: usize = 254;
    const NAME: &str = "subfields-cite-count";
}

impl MappableEntity for SubfieldsCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::gen::a1_entity_mapping::Subfields {
    type AttributeEntity = SubfieldsCiteCount;
}

impl Entity for SubfieldsCitSubfields {
    type T = [u32; 253];
    const N: usize = 254;
    const NAME: &str = "subfields-cit-subfields";
}

impl MappableEntity for SubfieldsCitSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsCitSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsCitSubfields;
}

impl Entity for SubfieldsRefSubfields {
    type T = [u32; 253];
    const N: usize = 254;
    const NAME: &str = "subfields-ref-subfields";
}

impl MappableEntity for SubfieldsRefSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsRefSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::RefSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsRefSubfields;
}

impl Entity for SubfieldsTopPaperSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 254;
    const NAME: &str = "subfields-top-paper-subfields";
}

impl MappableEntity for SubfieldsTopPaperSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopPaperSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperSfMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsTopPaperSubfields;
}

impl Entity for SubfieldsTopCitingSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 254;
    const NAME: &str = "subfields-top-citing-subfields";
}

impl MappableEntity for SubfieldsTopCitingSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopCitingSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingSfMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsTopCitingSubfields;
}

impl Entity for SubfieldsTopPaperTopics {
    type T = [(u32, u16); 8];
    const N: usize = 254;
    const NAME: &str = "subfields-top-paper-topics";
}

impl MappableEntity for SubfieldsTopPaperTopics {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopPaperTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperTopicMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsTopPaperTopics;
}

impl Entity for SubfieldsTopCitingTopics {
    type T = [(u32, u16); 8];
    const N: usize = 254;
    const NAME: &str = "subfields-top-citing-topics";
}

impl MappableEntity for SubfieldsTopCitingTopics {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopCitingTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingTopicMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsTopCitingTopics;
}

impl Entity for SubfieldsTopPaperAuthors {
    type T = [(u32, u32); 25];
    const N: usize = 254;
    const NAME: &str = "subfields-top-paper-authors";
}

impl MappableEntity for SubfieldsTopPaperAuthors {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopPaperAuthors {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top15AuthorMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsTopPaperAuthors;
}

impl Entity for SubfieldsTopJournals {
    type T = [(u32, u16); 5];
    const N: usize = 254;
    const NAME: &str = "subfields-top-journals";
}

impl MappableEntity for SubfieldsTopJournals {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopJournals {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopJournalMarker> for crate::gen::a1_entity_mapping::Subfields {
    type AttributeEntity = SubfieldsTopJournals;
}

impl Entity for SubfieldsTopAffCountries {
    type T = [(u32, u8); 3];
    const N: usize = 254;
    const NAME: &str = "subfields-top-aff-countries";
}

impl MappableEntity for SubfieldsTopAffCountries {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTopAffCountries {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top3AffCountryMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsTopAffCountries;
}

impl Entity for SubfieldsRelInsts {
    type T = [crate::steps::derive_links2::InstRelation; 8];
    const N: usize = 254;
    const NAME: &str = "subfields-rel-insts";
}

impl MappableEntity for SubfieldsRelInsts {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsRelInsts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::InstRelMarker> for crate::gen::a1_entity_mapping::Subfields {
    type AttributeEntity = SubfieldsRelInsts;
}

impl Entity for SubfieldsPapersYearly {
    type T = [u32; 11];
    const N: usize = 254;
    const NAME: &str = "subfields-papers-yearly";
}

impl MappableEntity for SubfieldsPapersYearly {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsPapersYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyPapersMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsPapersYearly;
}

impl Entity for SubfieldsCitationsYearly {
    type T = [u32; 11];
    const N: usize = 254;
    const NAME: &str = "subfields-citations-yearly";
}

impl MappableEntity for SubfieldsCitationsYearly {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsCitationsYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyCitationsMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsCitationsYearly;
}

impl Entity for SubfieldsExpectedEra {
    type T = [f32; 11];
    const N: usize = 254;
    const NAME: &str = "subfields-expected-era";
}

impl MappableEntity for SubfieldsExpectedEra {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsExpectedEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedEraMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsExpectedEra;
}

impl Entity for SubfieldsExpectedTotal {
    type T = f32;
    const N: usize = 254;
    const NAME: &str = "subfields-expected-total";
}

impl MappableEntity for SubfieldsExpectedTotal {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsExpectedTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTotalMarker>
    for crate::gen::a1_entity_mapping::Subfields
{
    type AttributeEntity = SubfieldsExpectedTotal;
}

impl Entity for SubfieldsTimeline {
    type T = crate::timeline::TimelineRec;
    const N: usize = 254;
    const NAME: &str = "subfields-timeline";
}

impl MappableEntity for SubfieldsTimeline {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldsTimeline {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TimelineMarker> for crate::gen::a1_entity_mapping::Subfields {
    type AttributeEntity = SubfieldsTimeline;
}

impl Entity for TopicsCiteCount {
    type T = u32;
    const N: usize = 4518;
    const NAME: &str = "topics-cite-count";
}

impl MappableEntity for TopicsCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsCiteCount;
}

impl Entity for TopicsCitSubfields {
    type T = [u32; 253];
    const N: usize = 4518;
    const NAME: &str = "topics-cit-subfields";
}

impl MappableEntity for TopicsCitSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsCitSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Topics
{
    type AttributeEntity = TopicsCitSubfields;
}

impl Entity for TopicsRefSubfields {
    type T = [u32; 253];
    const N: usize = 4518;
    const NAME: &str = "topics-ref-subfields";
}

impl MappableEntity for TopicsRefSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsRefSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::RefSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Topics
{
    type AttributeEntity = TopicsRefSubfields;
}

impl Entity for TopicsTopPaperSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 4518;
    const NAME: &str = "topics-top-paper-subfields";
}

impl MappableEntity for TopicsTopPaperSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopPaperSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperSfMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsTopPaperSubfields;
}

impl Entity for TopicsTopCitingSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 4518;
    const NAME: &str = "topics-top-citing-subfields";
}

impl MappableEntity for TopicsTopCitingSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopCitingSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingSfMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsTopCitingSubfields;
}

impl Entity for TopicsTopPaperTopics {
    type T = [(u32, u16); 8];
    const N: usize = 4518;
    const NAME: &str = "topics-top-paper-topics";
}

impl MappableEntity for TopicsTopPaperTopics {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopPaperTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperTopicMarker>
    for crate::gen::a1_entity_mapping::Topics
{
    type AttributeEntity = TopicsTopPaperTopics;
}

impl Entity for TopicsTopCitingTopics {
    type T = [(u32, u16); 8];
    const N: usize = 4518;
    const NAME: &str = "topics-top-citing-topics";
}

impl MappableEntity for TopicsTopCitingTopics {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopCitingTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingTopicMarker>
    for crate::gen::a1_entity_mapping::Topics
{
    type AttributeEntity = TopicsTopCitingTopics;
}

impl Entity for TopicsTopPaperAuthors {
    type T = [(u32, u32); 25];
    const N: usize = 4518;
    const NAME: &str = "topics-top-paper-authors";
}

impl MappableEntity for TopicsTopPaperAuthors {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopPaperAuthors {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top15AuthorMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsTopPaperAuthors;
}

impl Entity for TopicsTopJournals {
    type T = [(u32, u16); 5];
    const N: usize = 4518;
    const NAME: &str = "topics-top-journals";
}

impl MappableEntity for TopicsTopJournals {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopJournals {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopJournalMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsTopJournals;
}

impl Entity for TopicsTopAffCountries {
    type T = [(u32, u8); 3];
    const N: usize = 4518;
    const NAME: &str = "topics-top-aff-countries";
}

impl MappableEntity for TopicsTopAffCountries {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsTopAffCountries {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top3AffCountryMarker>
    for crate::gen::a1_entity_mapping::Topics
{
    type AttributeEntity = TopicsTopAffCountries;
}

impl Entity for TopicsRelInsts {
    type T = [crate::steps::derive_links2::InstRelation; 8];
    const N: usize = 4518;
    const NAME: &str = "topics-rel-insts";
}

impl MappableEntity for TopicsRelInsts {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsRelInsts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::InstRelMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsRelInsts;
}

impl Entity for TopicsPapersYearly {
    type T = [u32; 11];
    const N: usize = 4518;
    const NAME: &str = "topics-papers-yearly";
}

impl MappableEntity for TopicsPapersYearly {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsPapersYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyPapersMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsPapersYearly;
}

impl Entity for TopicsCitationsYearly {
    type T = [u32; 11];
    const N: usize = 4518;
    const NAME: &str = "topics-citations-yearly";
}

impl MappableEntity for TopicsCitationsYearly {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsCitationsYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyCitationsMarker>
    for crate::gen::a1_entity_mapping::Topics
{
    type AttributeEntity = TopicsCitationsYearly;
}

impl Entity for TopicsExpectedEra {
    type T = [f32; 11];
    const N: usize = 4518;
    const NAME: &str = "topics-expected-era";
}

impl MappableEntity for TopicsExpectedEra {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsExpectedEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedEraMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsExpectedEra;
}

impl Entity for TopicsExpectedTotal {
    type T = f32;
    const N: usize = 4518;
    const NAME: &str = "topics-expected-total";
}

impl MappableEntity for TopicsExpectedTotal {
    type KeyType = usize;
}

impl NamespacedEntity for TopicsExpectedTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTotalMarker> for crate::gen::a1_entity_mapping::Topics {
    type AttributeEntity = TopicsExpectedTotal;
}

impl Entity for InstitutionsCiteCount {
    type T = u32;
    const N: usize = 31615;
    const NAME: &str = "institutions-cite-count";
}

impl MappableEntity for InstitutionsCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsCiteCount;
}

impl Entity for InstitutionsCitSubfields {
    type T = [u32; 253];
    const N: usize = 31615;
    const NAME: &str = "institutions-cit-subfields";
}

impl MappableEntity for InstitutionsCitSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsCitSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsCitSubfields;
}

impl Entity for InstitutionsRefSubfields {
    type T = [u32; 253];
    const N: usize = 31615;
    const NAME: &str = "institutions-ref-subfields";
}

impl MappableEntity for InstitutionsRefSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsRefSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::RefSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsRefSubfields;
}

impl Entity for InstitutionsTopPaperSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-paper-subfields";
}

impl MappableEntity for InstitutionsTopPaperSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopPaperSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperSfMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopPaperSubfields;
}

impl Entity for InstitutionsTopCitingSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-citing-subfields";
}

impl MappableEntity for InstitutionsTopCitingSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopCitingSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingSfMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopCitingSubfields;
}

impl Entity for InstitutionsTopPaperTopics {
    type T = [(u32, u16); 8];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-paper-topics";
}

impl MappableEntity for InstitutionsTopPaperTopics {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopPaperTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperTopicMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopPaperTopics;
}

impl Entity for InstitutionsTopCitingTopics {
    type T = [(u32, u16); 8];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-citing-topics";
}

impl MappableEntity for InstitutionsTopCitingTopics {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopCitingTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingTopicMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopCitingTopics;
}

impl Entity for InstitutionsTopPaperAuthors {
    type T = [(u32, u32); 25];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-paper-authors";
}

impl MappableEntity for InstitutionsTopPaperAuthors {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopPaperAuthors {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top15AuthorMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopPaperAuthors;
}

impl Entity for InstitutionsTopJournals {
    type T = [(u32, u16); 5];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-journals";
}

impl MappableEntity for InstitutionsTopJournals {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopJournals {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopJournalMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopJournals;
}

impl Entity for InstitutionsTopAffCountries {
    type T = [(u32, u8); 3];
    const N: usize = 31615;
    const NAME: &str = "institutions-top-aff-countries";
}

impl MappableEntity for InstitutionsTopAffCountries {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTopAffCountries {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top3AffCountryMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTopAffCountries;
}

impl Entity for InstitutionsRelInsts {
    type T = [crate::steps::derive_links2::InstRelation; 8];
    const N: usize = 31615;
    const NAME: &str = "institutions-rel-insts";
}

impl MappableEntity for InstitutionsRelInsts {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsRelInsts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::InstRelMarker> for crate::gen::a1_entity_mapping::Institutions {
    type AttributeEntity = InstitutionsRelInsts;
}

impl Entity for InstitutionsPapersYearly {
    type T = [u32; 11];
    const N: usize = 31615;
    const NAME: &str = "institutions-papers-yearly";
}

impl MappableEntity for InstitutionsPapersYearly {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsPapersYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyPapersMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsPapersYearly;
}

impl Entity for InstitutionsCitationsYearly {
    type T = [u32; 11];
    const N: usize = 31615;
    const NAME: &str = "institutions-citations-yearly";
}

impl MappableEntity for InstitutionsCitationsYearly {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsCitationsYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyCitationsMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsCitationsYearly;
}

impl Entity for InstitutionsExpectedEra {
    type T = [f32; 11];
    const N: usize = 31615;
    const NAME: &str = "institutions-expected-era";
}

impl MappableEntity for InstitutionsExpectedEra {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsExpectedEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedEraMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsExpectedEra;
}

impl Entity for InstitutionsExpectedTotal {
    type T = f32;
    const N: usize = 31615;
    const NAME: &str = "institutions-expected-total";
}

impl MappableEntity for InstitutionsExpectedTotal {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsExpectedTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTotalMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsExpectedTotal;
}

impl Entity for InstitutionsSharedCreditImpactEra {
    type T = crate::steps::derive_links2::SharedCreditImpactEra;
    const N: usize = 31615;
    const NAME: &str = "institutions-shared-credit-impact-era";
}

impl MappableEntity for InstitutionsSharedCreditImpactEra {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsSharedCreditImpactEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::SharedCreditImpactEraMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsSharedCreditImpactEra;
}

impl Entity for InstitutionsSharedCreditImpactTotal {
    type T = crate::steps::derive_links2::SharedCreditImpactTotal;
    const N: usize = 31615;
    const NAME: &str = "institutions-shared-credit-impact-total";
}

impl MappableEntity for InstitutionsSharedCreditImpactTotal {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsSharedCreditImpactTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::SharedCreditImpactTotalMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsSharedCreditImpactTotal;
}

impl Entity for InstitutionsTimeline {
    type T = crate::timeline::TimelineRec;
    const N: usize = 31615;
    const NAME: &str = "institutions-timeline";
}

impl MappableEntity for InstitutionsTimeline {
    type KeyType = usize;
}

impl NamespacedEntity for InstitutionsTimeline {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TimelineMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionsTimeline;
}

impl Entity for AuthorsCiteCount {
    type T = u32;
    const N: usize = 4196299;
    const NAME: &str = "authors-cite-count";
}

impl MappableEntity for AuthorsCiteCount {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsCiteCount {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsCiteCount;
}

impl Entity for AuthorsCitSubfields {
    type T = [u32; 253];
    const N: usize = 4196299;
    const NAME: &str = "authors-cit-subfields";
}

impl MappableEntity for AuthorsCitSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsCitSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CitSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsCitSubfields;
}

impl Entity for AuthorsRefSubfields {
    type T = [u32; 253];
    const N: usize = 4196299;
    const NAME: &str = "authors-ref-subfields";
}

impl MappableEntity for AuthorsRefSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsRefSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::RefSubfieldsArrayMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsRefSubfields;
}

impl Entity for AuthorsTopPaperSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-paper-subfields";
}

impl MappableEntity for AuthorsTopPaperSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopPaperSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperSfMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsTopPaperSubfields;
}

impl Entity for AuthorsTopCitingSubfields {
    type T = [(u32, u8); 5];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-citing-subfields";
}

impl MappableEntity for AuthorsTopCitingSubfields {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopCitingSubfields {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingSfMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsTopCitingSubfields;
}

impl Entity for AuthorsTopPaperTopics {
    type T = [(u32, u16); 8];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-paper-topics";
}

impl MappableEntity for AuthorsTopPaperTopics {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopPaperTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNPaperTopicMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsTopPaperTopics;
}

impl Entity for AuthorsTopCitingTopics {
    type T = [(u32, u16); 8];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-citing-topics";
}

impl MappableEntity for AuthorsTopCitingTopics {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopCitingTopics {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopNCitingTopicMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsTopCitingTopics;
}

impl Entity for AuthorsTopPaperAuthors {
    type T = [(u32, u32); 25];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-paper-authors";
}

impl MappableEntity for AuthorsTopPaperAuthors {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopPaperAuthors {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top15AuthorMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsTopPaperAuthors;
}

impl Entity for AuthorsTopJournals {
    type T = [(u32, u16); 5];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-journals";
}

impl MappableEntity for AuthorsTopJournals {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopJournals {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::TopJournalMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsTopJournals;
}

impl Entity for AuthorsTopAffCountries {
    type T = [(u32, u8); 3];
    const N: usize = 4196299;
    const NAME: &str = "authors-top-aff-countries";
}

impl MappableEntity for AuthorsTopAffCountries {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsTopAffCountries {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::Top3AffCountryMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsTopAffCountries;
}

impl Entity for AuthorsRelInsts {
    type T = [crate::steps::derive_links2::InstRelation; 8];
    const N: usize = 4196299;
    const NAME: &str = "authors-rel-insts";
}

impl MappableEntity for AuthorsRelInsts {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsRelInsts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::InstRelMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsRelInsts;
}

impl Entity for AuthorsPapersYearly {
    type T = [u32; 11];
    const N: usize = 4196299;
    const NAME: &str = "authors-papers-yearly";
}

impl MappableEntity for AuthorsPapersYearly {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsPapersYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyPapersMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsPapersYearly;
}

impl Entity for AuthorsCitationsYearly {
    type T = [u32; 11];
    const N: usize = 4196299;
    const NAME: &str = "authors-citations-yearly";
}

impl MappableEntity for AuthorsCitationsYearly {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsCitationsYearly {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearlyCitationsMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsCitationsYearly;
}

impl Entity for AuthorsExpectedEra {
    type T = [f32; 11];
    const N: usize = 4196299;
    const NAME: &str = "authors-expected-era";
}

impl MappableEntity for AuthorsExpectedEra {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsExpectedEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedEraMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsExpectedEra;
}

impl Entity for AuthorsExpectedTotal {
    type T = f32;
    const N: usize = 4196299;
    const NAME: &str = "authors-expected-total";
}

impl MappableEntity for AuthorsExpectedTotal {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsExpectedTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::ExpectedTotalMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsExpectedTotal;
}

impl Entity for AuthorsSharedCreditImpactEra {
    type T = crate::steps::derive_links2::SharedCreditImpactEra;
    const N: usize = 4196299;
    const NAME: &str = "authors-shared-credit-impact-era";
}

impl MappableEntity for AuthorsSharedCreditImpactEra {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsSharedCreditImpactEra {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::SharedCreditImpactEraMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsSharedCreditImpactEra;
}

impl Entity for AuthorsSharedCreditImpactTotal {
    type T = crate::steps::derive_links2::SharedCreditImpactTotal;
    const N: usize = 4196299;
    const NAME: &str = "authors-shared-credit-impact-total";
}

impl MappableEntity for AuthorsSharedCreditImpactTotal {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsSharedCreditImpactTotal {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::SharedCreditImpactTotalMarker>
    for crate::gen::a1_entity_mapping::Authors
{
    type AttributeEntity = AuthorsSharedCreditImpactTotal;
}

impl Entity for SourcePairsByPath {
    type T = ([u16; 2], u32);
    const N: usize = 172423116;
    const NAME: &str = "source-pairs-by-path";
}

impl MappableEntity for SourcePairsByPath {
    type KeyType = usize;
}

impl NamespacedEntity for SourcePairsByPath {
    const NS: &str = "derive_links2";
}

impl Entity for SubfieldPairsByPath {
    type T = ([u8; 2], u32);
    const N: usize = 31619;
    const NAME: &str = "subfield-pairs-by-path";
}

impl MappableEntity for SubfieldPairsByPath {
    type KeyType = usize;
}

impl NamespacedEntity for SubfieldPairsByPath {
    const NS: &str = "derive_links2";
}

impl Entity for AuthorsYearCentroid {
    type T = f32;
    const N: usize = 4196299;
    const NAME: &str = "authors-year-centroid";
}

impl MappableEntity for AuthorsYearCentroid {
    type KeyType = usize;
}

impl NamespacedEntity for AuthorsYearCentroid {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::YearCentroidMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorsYearCentroid;
}

impl Entity for WorkCitingCounts {
    type T = u32;
    const N: usize = 98330459;
    const NAME: &str = "work-citing-counts";
}

impl MappableEntity for WorkCitingCounts {
    type KeyType = usize;
}

impl NamespacedEntity for WorkCitingCounts {
    const NS: &str = "derive_links2";
}

impl MarkedAttribute<crate::common::CiteCountMarker> for crate::gen::a1_entity_mapping::Works {
    type AttributeEntity = WorkCitingCounts;
}

impl Entity for AuthorWorks {
    type T = Box<[u32]>;
    const N: usize = 4196299;
    const NAME: &str = "author-works";
}

impl MappableEntity for AuthorWorks {
    type KeyType = usize;
}

impl VariableSizeAttribute for AuthorWorks {
    type SizeType = u16;
    type LocType = u32;
}

impl NamespacedEntity for AuthorWorks {
    const NS: &str = "derive_links2";
}

impl Link for AuthorWorks {
    type Source = crate::gen::a1_entity_mapping::Authors;
    type Target = crate::gen::a1_entity_mapping::Works;
}

impl MarkedAttribute<crate::common::MainWorkMarker> for crate::gen::a1_entity_mapping::Authors {
    type AttributeEntity = AuthorWorks;
}

impl Entity for InstitutionWorks {
    type T = Box<[u32]>;
    const N: usize = 31615;
    const NAME: &str = "institution-works";
}

impl MappableEntity for InstitutionWorks {
    type KeyType = usize;
}

impl VariableSizeAttribute for InstitutionWorks {
    type SizeType = u32;
    type LocType = u32;
}

impl NamespacedEntity for InstitutionWorks {
    const NS: &str = "derive_links2";
}

impl Link for InstitutionWorks {
    type Source = crate::gen::a1_entity_mapping::Institutions;
    type Target = crate::gen::a1_entity_mapping::Works;
}

impl MarkedAttribute<crate::common::MainWorkMarker>
    for crate::gen::a1_entity_mapping::Institutions
{
    type AttributeEntity = InstitutionWorks;
}

impl Entity for SubfieldWorks {
    type T = Box<[u32]>;
    const N: usize = 254;
    const NAME: &str = "subfield-works";
}

impl MappableEntity for SubfieldWorks {
    type KeyType = usize;
}

impl VariableSizeAttribute for SubfieldWorks {
    type SizeType = u32;
    type LocType = u32;
}

impl NamespacedEntity for SubfieldWorks {
    const NS: &str = "derive_links2";
}

impl Link for SubfieldWorks {
    type Source = crate::gen::a1_entity_mapping::Subfields;
    type Target = crate::gen::a1_entity_mapping::Works;
}

impl MarkedAttribute<crate::common::MainWorkMarker> for crate::gen::a1_entity_mapping::Subfields {
    type AttributeEntity = SubfieldWorks;
}

impl Entity for WorkCountries {
    type T = Box<[u8]>;
    const N: usize = 98330459;
    const NAME: &str = "work-countries";
}

impl MappableEntity for WorkCountries {
    type KeyType = usize;
}

impl VariableSizeAttribute for WorkCountries {
    type SizeType = u8;
    type LocType = u32;
}

impl NamespacedEntity for WorkCountries {
    const NS: &str = "derive_links2";
}

impl Entity for WorkTopSource {
    type T = u16;
    const N: usize = 98330459;
    const NAME: &str = "work-top-source";
}

impl MappableEntity for WorkTopSource {
    type KeyType = usize;
}

impl NamespacedEntity for WorkTopSource {
    const NS: &str = "derive_links2";
}
