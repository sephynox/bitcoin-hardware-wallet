#ifndef __ARDUCAMLINK_H
#define __ARDUCAMLINK_H
#include "Arducam_Mega.h"
#include "camera.h"
#include <stdint.h>

#define READ_IMAGE_LENGTH 255

class ArducamLink
{
  public:
    uint8_t uartCommandProcessing(Arducam_Mega*, uint8_t*);

  public:
    ArducamLink();
    ~ArducamLink();
    void arducamUartBegin(uint32_t);
    void reportCameraInfo(Arducam_Mega*);
    void reportVerInfo(Arducam_Mega* myCamera);
    void reportSdkVerInfo(Arducam_Mega* myCamera);
    void cameraGetPicture(Arducam_Mega*);
    void arducamFlush(void);
    void send_data_pack(char cmd_type, char* msg);

  public:
    void printf(char* buff);
    void arducamUartWrite(uint8_t);
    void arducamUartWriteBuff(uint8_t*, uint16_t);
    uint32_t arducamUartAvailable(void);
    uint8_t arducamUartRead(void);
};

#endif // __ARDUCAMLINK_H
