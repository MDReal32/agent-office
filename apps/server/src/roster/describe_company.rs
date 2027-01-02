use crate::company::company_facts::CompanyFacts;

pub fn describe_company(company: &CompanyFacts) -> String {
    let CompanyFacts {
        company,
        country,
        market,
        language,
        currency,
        time_zone,
        weekend,
        ..
    } = company;

    format!(
        "{company} works from {country}, in the time zone {time_zone}. Its customers are in {market}, people around it speak {language}, it counts in {currency} and its weekend is {weekend}. Give a new person a first name people have in {country}."
    )
}
