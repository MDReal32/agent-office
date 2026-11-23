import { HttpStatus, Injectable, Logger } from "@nestjs/common";

import { env } from "../env";
import { ADMIN_ACCESS_CHECK_TIMEOUT_MS, ADMIN_OFFICE_ACCESS_PATH } from "./const";
import { AdminPanelUnavailableException } from "./exceptions/admin-panel-unavailable.exception";
import { AdminSignInRequiredException } from "./exceptions/admin-sign-in-required.exception";
import { OfficeAccessDeniedException } from "./exceptions/office-access-denied.exception";

/**
 * The office keeps no accounts. It hands the admin's access token to the admin panel, which knows
 * whether the token is valid, whether the admin still exists and whether their roles allow the office.
 */
@Injectable()
export class AdminPanelAccessService {
  private readonly logger = new Logger(AdminPanelAccessService.name);

  async assertOfficeAccess(accessToken: string) {
    const status = await this.requestOfficeAccess(accessToken);

    if (status === HttpStatus.NO_CONTENT) {
      return;
    }
    if (status === HttpStatus.UNAUTHORIZED) {
      throw new AdminSignInRequiredException();
    }
    if (status === HttpStatus.FORBIDDEN) {
      throw new OfficeAccessDeniedException();
    }

    this.logger.warn(`The admin panel answered the office access check with ${status}`);
    throw new AdminPanelUnavailableException(new Error(`unexpected status ${status}`));
  }

  private async requestOfficeAccess(accessToken: string) {
    try {
      const response = await fetch(new URL(ADMIN_OFFICE_ACCESS_PATH, env.ADMIN_API_URL), {
        headers: { authorization: `Bearer ${accessToken}` },
        signal: AbortSignal.timeout(ADMIN_ACCESS_CHECK_TIMEOUT_MS)
      });
      return response.status;
    } catch (error) {
      this.logger.warn(`The admin panel could not be reached for the office access check: ${String(error)}`);
      throw new AdminPanelUnavailableException(error);
    }
  }
}
